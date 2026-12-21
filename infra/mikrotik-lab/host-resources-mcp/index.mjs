#!/usr/bin/env node
// RoamNet host-resources MCP server.
// Exposes the host's libvirt/KVM, Podman, USB, serial, disk and filesystem
// resources to OpenCode. Runs as the invoking user; no shell interpolation of
// tool arguments (execFile with explicit argv).
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { readFile, stat } from "node:fs/promises";
import { z } from "zod";

const run = promisify(execFile);
const VERSION = "1.0.0";

const ok = (data) => ({
  content: [{ type: "text", text: typeof data === "string" ? data : JSON.stringify(data, null, 2) }],
});
const fail = (err) => ({
  isError: true,
  content: [{ type: "text", text: `Host resource error: ${err instanceof Error ? err.message : String(err)}` }],
});

async function exec(bin, args = [], { timeout = 20000, maxBuffer = 8 * 1024 * 1024 } = {}) {
  const { stdout, stderr } = await run(bin, args, { timeout, maxBuffer });
  return { command: [bin, ...args].join(" "), stdout: stdout.trim(), stderr: stderr.trim() };
}

const server = new McpServer(
  { name: "roamnet-host-resources", version: VERSION },
  {
    instructions:
      "Host resources for the RoamNet lab: libvirt/KVM domains and networks, Podman containers, " +
      "USB and serial devices, VM disks, and host filesystem. Commands run as the OpenCode user. " +
      "Destructive operations require confirm:true. Never expose lab management ports publicly.",
  },
);

// ---------------------------------------------------------------------------
// Identity / overview
// ---------------------------------------------------------------------------
server.registerTool(
  "host_system_info",
  {
    title: "Host system information",
    description: "Hostname, kernel, OS, CPU count, memory and disk usage of the lab host.",
    inputSchema: {},
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async () => {
    try {
      const [uname, free, df, uptime] = await Promise.all([
        exec("uname", ["-a"]),
        exec("free", ["-h"]),
        exec("df", ["-h", "/", "/home"]),
        exec("uptime"),
      ]);
      return ok({ uname: uname.stdout, memory: free.stdout, disk: df.stdout, uptime: uptime.stdout });
    } catch (e) {
      return fail(e);
    }
  },
);

// ---------------------------------------------------------------------------
// libvirt / KVM
// ---------------------------------------------------------------------------
const DESTRUCTIVE_VIRSH = new Set(["destroy", "undefine", "remove", "delete", "detach-device", "detach-disk", "detach-interface", "shutdown", "suspend"]);

server.registerTool(
  "host_virsh",
  {
    title: "Run a virsh command on the system libvirt connection",
    description:
      "Run virsh against qemu:///system with explicit argv. Example: {args:['domstate','roamnet-chr']}. " +
      "State-changing/destructive commands require confirm:true.",
    inputSchema: {
      args: z.array(z.string()).min(1).describe("virsh arguments, e.g. ['list','--all'] or ['dominfo','roamnet-chr']."),
      confirm: z.boolean().optional().describe("Required true for destroy/undefine/shutdown/suspend/detach operations."),
    },
    annotations: { readOnlyHint: false, destructiveHint: true, idempotentHint: false, openWorldHint: true },
  },
  async ({ args, confirm }) => {
    try {
      const verb = args.find((a) => !a.startsWith("-")) ?? "";
      if (DESTRUCTIVE_VIRSH.has(verb) && confirm !== true) {
        return fail(`virsh ${verb} is state-changing; pass confirm:true to proceed`);
      }
      return ok(await exec("virsh", ["-c", "qemu:///system", ...args]));
    } catch (e) {
      return fail(e);
    }
  },
);

server.registerTool(
  "host_vm_disks",
  {
    title: "Inspect VM disk images",
    description: "qemu-img info for the CHR disk and any other qcow2 image under the lab images directory.",
    inputSchema: {
      path: z.string().optional().describe("Optional absolute path to a disk image; defaults to the CHR qcow2."),
    },
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async ({ path }) => {
    try {
      const target = path ?? "/home/robotics1025/roamnet-lab/images/roamnet-chr.qcow2";
      // -U allows reading a qcow2 whose write lock is held by the running VM.
      const info = await exec("qemu-img", ["info", "-U", target]);
      const s = await stat(target);
      return ok({ path: target, bytes: s.size, info: info.stdout });
    } catch (e) {
      return fail(e);
    }
  },
);

server.registerTool(
  "host_vm_console",
  {
    title: "Read the CHR VNC display and serial console details",
    description: "Return the VNC display URI and serial/console device paths for roamnet-chr.",
    inputSchema: {},
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async () => {
    try {
      const [display, xml] = await Promise.all([
        exec("virsh", ["-c", "qemu:///system", "domdisplay", "roamnet-chr", "--type", "vnc"]),
        exec("virsh", ["-c", "qemu:///system", "dumpxml", "roamnet-chr"]),
      ]);
      const serials = [...xml.stdout.matchAll(/<serial type='([^']+)'>([\s\S]*?)<\/serial>/g)].map((m) => ({
        type: m[1],
        body: m[2].trim(),
      }));
      return ok({ vnc: display.stdout || "none", serials });
    } catch (e) {
      return fail(e);
    }
  },
);

// ---------------------------------------------------------------------------
// Podman
// ---------------------------------------------------------------------------
const DESTRUCTIVE_PODMAN = new Set(["rm", "stop", "kill", "prune", "system", "volume", "network"]);

server.registerTool(
  "host_podman",
  {
    title: "Run a Podman command",
    description:
      "Run podman with explicit argv. Example: {args:['ps','-a']}. " +
      "Destructive commands (rm/stop/kill/prune/system/volume/network) require confirm:true.",
    inputSchema: {
      args: z.array(z.string()).min(1).describe("podman arguments, e.g. ['ps','--filter','name=roamnet-']."),
      confirm: z.boolean().optional().describe("Required true for destructive operations."),
    },
    annotations: { readOnlyHint: false, destructiveHint: true, idempotentHint: false, openWorldHint: true },
  },
  async ({ args, confirm }) => {
    try {
      const verb = args[0];
      if (DESTRUCTIVE_PODMAN.has(verb) && confirm !== true) {
        return fail(`podman ${verb} is state-changing; pass confirm:true to proceed`);
      }
      return ok(await exec("podman", args));
    } catch (e) {
      return fail(e);
    }
  },
);

// ---------------------------------------------------------------------------
// USB and serial
// ---------------------------------------------------------------------------
server.registerTool(
  "host_usb_devices",
  {
    title: "List USB devices",
    description: "List USB buses and devices attached to the host (lsusb), useful for VM passthrough.",
    inputSchema: {},
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async () => {
    try {
      return ok(await exec("lsusb"));
    } catch (e) {
      return fail(e);
    }
  },
);

server.registerTool(
  "host_serial_devices",
  {
    title: "List serial devices",
    description: "List /dev/ttyS*, /dev/ttyUSB* and /dev/serial/by-id with permissions, plus the user's groups.",
    inputSchema: {},
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async () => {
    try {
      const [ls, groups] = await Promise.all([
        exec("bash", ["-c", "ls -l /dev/ttyS* /dev/ttyUSB* /dev/serial/by-id/* 2>/dev/null || true"]),
        exec("id"),
      ]);
      return ok({ devices: ls.stdout, identity: groups.stdout });
    } catch (e) {
      return fail(e);
    }
  },
);

server.registerTool(
  "host_serial_read",
  {
    title: "Read bytes from a serial device",
    description:
      "Read from a host serial device for a bounded time. Requires membership of the dialout group. " +
      "Example: {device:'/dev/ttyS4', seconds:2}.",
    inputSchema: {
      device: z.string().regex(/^\/dev\/tty[A-Za-z0-9]+$/).describe("Absolute serial device path, e.g. /dev/ttyS4."),
      seconds: z.number().int().min(1).max(30).optional().describe("Read timeout in seconds (default 2)."),
    },
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: true },
  },
  async ({ device, seconds = 2 }) => {
    try {
      const stty = await exec("stty", ["-F", device, "-a"]);
      const data = await exec("timeout", [String(seconds), "dd", `if=${device}`, "bs=256", "count=1", "status=none"], {
        timeout: (seconds + 5) * 1000,
      });
      return ok({ device, settings: stty.stdout, bytes: data.stdout, stderr: data.stderr });
    } catch (e) {
      return fail(e);
    }
  },
);

// ---------------------------------------------------------------------------
// Host filesystem
// ---------------------------------------------------------------------------
server.registerTool(
  "host_filesystem_read_text",
  {
    title: "Read a text file from the host filesystem",
    description: "Read a UTF-8 text file by absolute path (limited to 2 MiB). Credentials are never redacted by this tool.",
    inputSchema: {
      path: z.string().describe("Absolute path to read, e.g. /home/robotics1025/roamnet-lab/README.md."),
      maxBytes: z.number().int().min(1).max(2 * 1024 * 1024).optional().describe("Maximum bytes to read (default 65536)."),
    },
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async ({ path, maxBytes = 65536 }) => {
    try {
      if (!path.startsWith("/")) throw new Error("path must be absolute");
      const s = await stat(path);
      if (!s.isFile()) throw new Error("path is not a regular file");
      const buf = await readFile(path);
      return ok({ path, size: s.size, truncated: buf.length > maxBytes, content: buf.subarray(0, maxBytes).toString("utf8") });
    } catch (e) {
      return fail(e);
    }
  },
);

server.registerTool(
  "host_filesystem_usage",
  {
    title: "Host filesystem usage for lab paths",
    description: "Disk usage of the lab directory, images and Podman storage.",
    inputSchema: {},
    annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
  },
  async () => {
    try {
      const [du, df] = await Promise.all([
        exec("du", ["-sh", "/home/robotics1025/roamnet-lab", "/home/robotics1025/roamnet-lab/images"]),
        exec("df", ["-h", "/"]),
      ]);
      return ok({ du: du.stdout, df: df.stdout });
    } catch (e) {
      return fail(e);
    }
  },
);

// ---------------------------------------------------------------------------
// Bootstrap
// ---------------------------------------------------------------------------
const shutdown = () => process.exit(0);
process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);

await server.connect(new StdioServerTransport());
console.error(`roamnet-host-resources ${VERSION} ready`);
