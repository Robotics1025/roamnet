import type { ApiClient } from "@/services/api-client";
import type { CreateVoucherInput, DashboardData, Plan, Router, Session, User, Voucher } from "@/types/domain";

const baseUrl = process.env.NEXT_PUBLIC_API_BASE_URL ?? "http://127.0.0.1:3000";
async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${baseUrl.replace(/\/$/, "")}/api${path}`, {
    ...init,
    headers: { "Content-Type": "application/json", ...init?.headers },
  });
  if (!response.ok) throw new Error(`API request failed (${response.status})`);
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

export const liveApi: ApiClient = {
  getDashboard: () => request<DashboardData>("/dashboard"),
  getUsers: () => request<User[]>("/users"),
  getVouchers: () => request<Voucher[]>("/vouchers"),
  createVouchers: (input: CreateVoucherInput) => request<Voucher[]>("/vouchers", { method: "POST", body: JSON.stringify(input) }),
  getPlans: () => request<Plan[]>("/plans"),
  getRouters: () => request<Router[]>("/routers"),
  getSessions: () => request<Session[]>("/sessions"),
  disconnectSession: (id: string) => request<void>(`/sessions/${encodeURIComponent(id)}`, { method: "DELETE" }),
};
