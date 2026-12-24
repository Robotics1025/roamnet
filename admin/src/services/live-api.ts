import type { ApiClient } from "@/services/api-client";
import type { CreatePlanInput, CreateUserInput, CreateVoucherInput, CustomerDetail, DeployRouterSshInput, NetworkAccessProvisionInput, Payment, RecordPaymentInput, Router, RouterInput } from "@/types/domain";

function authHeaders(): HeadersInit {
  const accessToken = typeof window === "undefined" ? null : window.sessionStorage.getItem("roamnet_access_token");
  return { "Content-Type": "application/json", ...(accessToken ? { Authorization: `Bearer ${accessToken}` } : {}) };
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`/backend${path}`, {
    ...init,
    headers: { ...authHeaders(), ...init?.headers },
  });
  if (!response.ok) {
    let message = `API request failed (${response.status})`;
    try {
      const body = (await response.json()) as { error?: string; message?: string };
      if (body?.error) message = body.error;
      else if (body?.message) message = body.message;
    } catch {
      // ignore non-JSON error bodies
    }
    if (response.status === 401 && typeof window !== "undefined") {
      // expired/missing token: clear local session and send to login
      window.sessionStorage.removeItem("roamnet_access_token");
      window.sessionStorage.removeItem("roamnet_refresh_token");
      if (window.location.pathname !== "/login") {
        window.location.replace("/login");
      }
    }
    throw new Error(message);
  }
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

function formatDuration(seconds: number): string {
  const hours = Math.round(seconds / 3600);
  if (hours < 24) return `${hours} hr${hours === 1 ? "" : "s"}`;
  const days = Math.round(hours / 24);
  return `${days} day${days === 1 ? "" : "s"}`;
}
function formatHeartbeat(seenAt: number): string {
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - seenAt);
  if (diff < 60) return `${diff} sec ago`;
  if (diff < 3600) return `${Math.floor(diff / 60)} min ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} hr ago`;
  return new Date(seenAt * 1000).toLocaleString();
}

function normalizeStatus(status: string): Router["status"] {
  const s = status.toLowerCase();
  if (s === "online") return "online";
  if (s === "warning" || s === "degraded" || s === "waiting" || s === "pending") return "warning";
  return "offline";
}

type ApiRouter = {
  router_id: string;
  status: string;
  seen_at: number;
  name?: string | null;
  site?: string | null;
  model?: string | null;
  management_address?: string | null;
  platform?: string | null;
  max_peers?: number;
  active_peers?: number;
  bandwidth_mbps?: number;
  wan_up?: boolean;
  tunnel_up?: boolean;
  cpu_percent?: number;
  latitude?: number | null;
  longitude?: number | null;
  registered_at?: number | null;
  notes?: string | null;
};

function mapRouter(router: ApiRouter): Router {
  return {
    id: router.router_id,
    name: router.name?.trim() || router.router_id,
    site: router.site?.trim() || "—",
    model: router.model?.trim() || (router.platform?.trim() || "—"),
    address: router.management_address?.trim() || "—",
    status: normalizeStatus(router.status),
    heartbeat: formatHeartbeat(router.seen_at),
    seenAt: router.seen_at || undefined,
    clients: router.active_peers ?? 0,
    maxPeers: router.max_peers ?? 50,
    activePeers: router.active_peers ?? 0,
    bandwidthMbps: router.bandwidth_mbps ?? 100,
    wanUp: router.wan_up ?? false,
    tunnelUp: router.tunnel_up ?? false,
    cpuPercent: router.cpu_percent ?? 0,
    platform: router.platform?.trim() || undefined,
    latitude: router.latitude ?? null,
    longitude: router.longitude ?? null,
    registeredAt: router.registered_at ? new Date(router.registered_at * 1000).toISOString() : undefined,
    notes: router.notes?.trim() || undefined,
  };
}

function formatRevenue(payments: { amount_cents: number; currency: string }[]): string {
  if (payments.length === 0) return "UGX 0";
  const byCurrency = new Map<string, number>();
  for (const p of payments) {
    const code = (p.currency || "UGX").toUpperCase();
    byCurrency.set(code, (byCurrency.get(code) ?? 0) + p.amount_cents);
  }
  return Array.from(byCurrency.entries())
    .map(([currency, cents]) => `${currency} ${(cents / 100).toLocaleString()}`)
    .join(" + ");
}

export const liveApi: ApiClient = {
  getDashboard: async () => {
    const [users, plans, routers, sessions, payments] = await Promise.all([
      liveApi.getUsers(),
      liveApi.getPlans(),
      liveApi.getRouters(),
      liveApi.getSessions(),
      request<{ amount_cents: number; currency: string }[]>("/payments"),
    ]);
    const revenue = formatRevenue(payments);
    const metrics = [
      { label: "Active bundles", value: String(plans.filter((plan) => plan.status === "active").length), delta: "", direction: "flat" as const, note: `${users.length} customers` },
      { label: "Money earned", value: revenue, delta: "", direction: "flat" as const, note: `${payments.length} payment${payments.length === 1 ? "" : "s"} recorded` },
      { label: "Live sessions", value: String(sessions.length), delta: "", direction: "flat" as const, note: "currently active" },
      { label: "Online routers", value: String(routers.filter((router) => router.status === "online").length), delta: "", direction: "flat" as const, note: `of ${routers.length} reporting routers` },
    ];
    const traffic = routers.length === 0 && sessions.length === 0
      ? []
      : routers
          .filter((r) => (r.bandwidthMbps ?? 0) > 0 || (r.activePeers ?? 0) > 0)
          .slice(0, 8)
          .map((r) => ({
            time: r.name.split(/\s+/)[0] || r.id,
            bandwidth: r.status === "online" ? (r.bandwidthMbps ?? 0) : r.status === "warning" ? Math.round((r.bandwidthMbps ?? 0) * 0.4) : 0,
            sessions: r.activePeers ?? r.clients ?? 0,
          }));
    return { metrics, traffic, queue: [], activity: [] };
  },
  getUsers: async () =>
    (await request<{ id: string; email: string; display_name: string; role?: string; status?: string; active_plan?: string | null }[]>("/users"))
      .filter((user) => user.role !== "admin")
      .map((user) => ({
        id: user.id,
        email: user.email,
        name: user.display_name,
        initials: user.display_name
          .split(/\s+/)
          .map((part) => part[0])
          .join("")
          .slice(0, 2)
          .toUpperCase(),
        plan: user.active_plan ?? "—",
        status: user.status === "active" ? ("active" as const) : ("pending" as const),
        usage: 0,
        quota: 0,
        joinedAt: "—",
      })),
  getCustomerDetails: async (id: string): Promise<CustomerDetail> => {
    const res = await request<{
      id: string;
      email: string;
      display_name: string;
      role: string;
      active_subscription: {
        subscription_id: string;
        plan_id: string;
        plan_name: string | null;
        duration_seconds: number | null;
        expires_at: number;
        status: string;
      } | null;
      payments: {
        id: string;
        user_id: string;
        amount_cents: number;
        currency: string;
        reference: string;
        status: string;
        recorded_at: number;
      }[];
    }>(`/users/${encodeURIComponent(id)}`);
    return {
      id: res.id,
      email: res.email,
      displayName: res.display_name,
      role: res.role,
      activeSubscription: res.active_subscription
        ? {
            subscriptionId: res.active_subscription.subscription_id,
            planId: res.active_subscription.plan_id,
            planName: res.active_subscription.plan_name,
            durationSeconds: res.active_subscription.duration_seconds,
            expiresAt: new Date(res.active_subscription.expires_at * 1000).toLocaleString(),
            status: res.active_subscription.status,
          }
        : null,
      payments: res.payments.map((p) => ({
        id: p.id,
        userId: p.user_id,
        amountCents: p.amount_cents,
        currency: p.currency,
        reference: p.reference,
        status: p.status,
        recordedAt: new Date(p.recorded_at * 1000).toLocaleString(),
      })),
    };
  },
  getPayments: async (): Promise<Payment[]> =>
    (
      await request<
        {
          id: string;
          user_id: string;
          amount_cents: number;
          currency: string;
          reference: string;
          status: string;
          recorded_at: number;
        }[]
      >("/payments")
    ).map((p) => ({
      id: p.id,
      userId: p.user_id,
      amountCents: p.amount_cents,
      currency: p.currency,
      reference: p.reference,
      status: p.status,
      recordedAt: new Date(p.recorded_at * 1000).toLocaleString(),
    })),
  createUser: async (input: CreateUserInput) =>
    request<{ id: string }>("/users", {
      method: "POST",
      body: JSON.stringify({
        email: input.email,
        display_name: input.displayName,
        password: input.password,
      }),
    }),
  recordPayment: async (input: RecordPaymentInput) => {
    const res = await request<{ payment_id: string }>("/payments", {
      method: "POST",
      body: JSON.stringify({
        user_id: input.userId,
        amount_cents: input.amountCents,
        currency: input.currency,
        reference: input.reference,
      }),
    });
    return { paymentId: res.payment_id };
  },
  getVouchers: async () => [],
  createVouchers: async (_input: CreateVoucherInput) => {
    throw new Error("Vouchers are deprecated; customers purchase bundles in-app.");
  },
  getPlans: async () =>
    (await request<{ id: string; name: string; price_cents: number; currency: string; data_limit_bytes: number; duration_seconds: number; speed_limit_kbps: number; active: boolean }[]>("/plans")).map((plan) => ({
      id: plan.id,
      name: plan.name,
      price: `${plan.currency} ${(plan.price_cents / 100).toLocaleString()}`,
      priceCents: plan.price_cents,
      currency: plan.currency,
      durationSeconds: plan.duration_seconds,
      speedLimitKbps: plan.speed_limit_kbps,
      period: formatDuration(plan.duration_seconds),
      allowance: `Unlimited · ${Math.round(plan.speed_limit_kbps / 1000)} Mbps`,
      subscribers: 0,
      status: plan.active ? "active" : "draft",
    })),
  createPlan: async (input: CreatePlanInput) => {
    const plan = await request<{ id: string; name: string; price_cents: number; currency: string; data_limit_bytes: number; duration_seconds: number; speed_limit_kbps: number; active: boolean }>("/plans", {
      method: "POST",
      body: JSON.stringify({
        name: input.name,
        price_cents: input.priceCents,
        currency: input.currency ?? "UGX",
        data_limit_bytes: input.dataLimitBytes,
        duration_seconds: input.durationSeconds,
        speed_limit_kbps: input.speedLimitKbps,
      }),
    });
    return {
      id: plan.id,
      name: plan.name,
      price: `${plan.currency} ${(plan.price_cents / 100).toLocaleString()}`,
      priceCents: plan.price_cents,
      currency: plan.currency,
      durationSeconds: plan.duration_seconds,
      speedLimitKbps: plan.speed_limit_kbps,
      period: formatDuration(plan.duration_seconds),
      allowance: `Unlimited · ${Math.round(plan.speed_limit_kbps / 1000)} Mbps`,
      subscribers: 0,
      status: plan.active ? "active" : "draft",
    };
  },
  updatePlan: async (id: string, input: CreatePlanInput & { active?: boolean }) => {
    const plan = await request<{ id: string; name: string; price_cents: number; currency: string; data_limit_bytes: number; duration_seconds: number; speed_limit_kbps: number; active: boolean }>(`/plans/${encodeURIComponent(id)}`, {
      method: "PUT",
      body: JSON.stringify({
        name: input.name,
        price_cents: input.priceCents,
        currency: input.currency ?? "UGX",
        data_limit_bytes: input.dataLimitBytes,
        duration_seconds: input.durationSeconds,
        speed_limit_kbps: input.speedLimitKbps,
        active: input.active ?? true,
      }),
    });
    return {
      id: plan.id,
      name: plan.name,
      price: `${plan.currency} ${(plan.price_cents / 100).toLocaleString()}`,
      priceCents: plan.price_cents,
      currency: plan.currency,
      durationSeconds: plan.duration_seconds,
      speedLimitKbps: plan.speed_limit_kbps,
      period: formatDuration(plan.duration_seconds),
      allowance: `Unlimited · ${Math.round(plan.speed_limit_kbps / 1000)} Mbps`,
      subscribers: 0,
      status: plan.active ? "active" : "draft",
    };
  },
  deletePlan: async (id: string) => {
    await request(`/plans/${encodeURIComponent(id)}`, { method: "DELETE" });
  },
  getRouters: async () => (await request<ApiRouter[]>("/routers")).map(mapRouter),
  createRouter: async (input: RouterInput) => {
    const created = await request<ApiRouter>("/routers", {
      method: "POST",
      body: JSON.stringify({
        name: input.name,
        site: input.site,
        model: input.model,
        management_address: input.address,
        platform: input.platform || undefined,
        max_peers: input.maxPeers ?? 50,
        bandwidth_mbps: input.bandwidthMbps ?? 100,
        latitude: input.latitude ?? undefined,
        longitude: input.longitude ?? undefined,
      }),
    });
    return mapRouter(created);
  },
  getRouterBootstrap: async (routerId: string) => {
    const res = await request<{ router_id: string; script: string }>(`/routers/${encodeURIComponent(routerId)}/bootstrap`);
    return { routerId: res.router_id, script: res.script };
  },
  deployRouterSsh: async (input: DeployRouterSshInput) => {
    const res = await request<{ router_id: string; status: string; output: string }>(`/routers/${encodeURIComponent(input.routerId)}/deploy-ssh`, {
      method: "POST",
      body: JSON.stringify({
        host: input.host,
        port: input.port ?? 22,
        username: input.username,
        password: input.password || undefined,
        private_key: input.privateKey || undefined,
        script: input.script || undefined,
      }),
    });
    return { routerId: res.router_id, status: res.status, output: res.output };
  },
  provisionNetworkAccess: async (input: NetworkAccessProvisionInput) => {
    const result = await request<{ router_id: string; status: string }>(`/routers/${encodeURIComponent(input.routerId)}/provision`, {
      method: "POST",
      body: JSON.stringify({
        user_id: input.userId,
        subscription_id: input.subscriptionId,
        hotspot_username: input.hotspotUsername,
        hotspot_password: input.hotspotPassword,
        hotspot_profile: input.hotspotProfile,
        queue_target: input.queueTarget,
        queue_max_limit: input.queueMaxLimit,
      }),
    });
    return { routerId: result.router_id, status: result.status };
  },
  getSessions: async () =>
    (await request<{ items: { id: string; username: string; status: string; nas_ip_address?: string; framed_ip_address?: string; started_at: number; usage: { total_bytes: number } }[] }>(
      "/sessions?page=1&page_size=100",
    )).items.map((session) => ({
      id: session.id,
      user: session.username,
      initials: session.username.slice(0, 2).toUpperCase(),
      location: "—",
      router: session.nas_ip_address ?? "—",
      ip: session.framed_ip_address ?? "—",
      startedAt: new Date(session.started_at * 1000).toISOString(),
      duration: "—",
      usage: `${(session.usage.total_bytes / 1_000_000).toFixed(1)} MB`,
      status: "active",
    })),
  disconnectSession: async (id: string) => {
    await request(`/sessions/${encodeURIComponent(id)}/disconnect`, { method: "POST" });
  },
};
