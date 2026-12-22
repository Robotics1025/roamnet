import type { ApiClient } from "@/services/api-client";
import type { CreateVoucherInput, DashboardData, Plan, Router, Session, User, Voucher } from "@/types/domain";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const accessToken = typeof window === "undefined" ? null : window.sessionStorage.getItem("roamnet_access_token");
  const response = await fetch(`/backend${path}`, {
    ...init,
    headers: { "Content-Type": "application/json", ...(accessToken ? { Authorization: `Bearer ${accessToken}` } : {}), ...init?.headers },
  });
  if (!response.ok) throw new Error(`API request failed (${response.status})`);
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

export const liveApi: ApiClient = {
  getDashboard: async () => {
    const [users, plans, routers, sessions] = await Promise.all([liveApi.getUsers(), liveApi.getPlans(), liveApi.getRouters(), liveApi.getSessions()]);
    const metrics = [{ label: "Customers", value: String(users.length), delta: "", direction: "flat" as const, note: "registered" }, { label: "Active plans", value: String(plans.filter((plan) => plan.status === "active").length), delta: "", direction: "flat" as const, note: "available" }, { label: "Live sessions", value: String(sessions.length), delta: "", direction: "flat" as const, note: "currently active" }, { label: "Online routers", value: String(routers.filter((router) => router.status === "online").length), delta: "", direction: "flat" as const, note: `of ${routers.length} reporting routers` }];
    return { metrics, traffic: [], queue: [], activity: [] };
  },
  getUsers: async () => (await request<{ id: string; email: string; display_name: string }[]>("/users")).map((user) => ({ id: user.id, email: user.email, name: user.display_name, initials: user.display_name.split(/\s+/).map((part) => part[0]).join("").slice(0, 2).toUpperCase(), plan: "—", status: "active", usage: 0, quota: 0, joinedAt: "—" })),
  getVouchers: async () => (await request<{ code: string; plan_id: string; redeemed_by?: string; expires_at?: number }[]>("/vouchers")).map((voucher) => ({ id: voucher.code, code: voucher.code, plan: voucher.plan_id, value: "—", status: voucher.redeemed_by ? "redeemed" : "available", createdAt: "—", redeemedBy: voucher.redeemed_by })),
  createVouchers: async (_input: CreateVoucherInput) => { throw new Error("Voucher creation is not supported by the API yet"); },
  getPlans: async () => (await request<{ id: string; name: string; price_cents: number; active: boolean }[]>("/plans")).map((plan) => ({ id: plan.id, name: plan.name, price: (plan.price_cents / 100).toFixed(2), period: "—", allowance: "—", subscribers: 0, status: plan.active ? "active" : "draft" })),
  getRouters: async () => (await request<{ router_id: string; status: string; seen_at: number }[]>("/routers")).map((router) => ({ id: router.router_id, name: router.router_id, site: "—", model: "—", address: "—", status: router.status === "online" ? "online" : "offline", heartbeat: new Date(router.seen_at * 1000).toISOString(), clients: 0 })),
  getSessions: async () => (await request<{ items: { id: string; username: string; status: string; nas_ip_address?: string; framed_ip_address?: string; started_at: number; usage: { total_bytes: number } }[] }>("/sessions?page=1&page_size=100")).items.map((session) => ({ id: session.id, user: session.username, initials: session.username.slice(0, 2).toUpperCase(), location: "—", router: session.nas_ip_address ?? "—", ip: session.framed_ip_address ?? "—", startedAt: new Date(session.started_at * 1000).toISOString(), duration: "—", usage: `${(session.usage.total_bytes / 1_000_000).toFixed(1)} MB`, status: "active" })),
  disconnectSession: async (id: string) => { await request(`/sessions/${encodeURIComponent(id)}/disconnect`, { method: "POST" }); },
};
