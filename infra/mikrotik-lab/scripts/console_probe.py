#!/usr/bin/env python3
"""One-off probe of the CHR serial console. Logs raw output to logs/console-probe.log."""
import pexpect
import time

child = pexpect.spawn(
    "sudo", ["-n", "virsh", "console", "roamnet-chr"],
    encoding="utf-8", timeout=10, dimensions=(60, 200),
)
child.logfile_read = open(
    "/home/robotics1025/roamnet-lab/logs/console-probe.log", "a", encoding="utf-8"
)
try:
    child.expect(r"Escape character", timeout=10)
    for i in range(12):
        child.sendline("")
        time.sleep(4)
        if "login:" in child.before or "login:" in child.buffer:
            print(f"PROBE: login prompt seen after attempt {i + 1}")
            child.sendline("admin")
            child.expect(pexpect.TIMEOUT, timeout=5)
            break
    else:
        print("PROBE: no login prompt after 12 attempts")
except pexpect.TIMEOUT as exc:
    print("PROBE: timeout:", exc)
finally:
    child.sendcontrol("]")
    child.close(force=True)
print("PROBE: done")
