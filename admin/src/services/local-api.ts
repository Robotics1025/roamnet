import type { ApiClient } from "@/services/api-client";
import type { Activity, CreatePlanInput, CreateUserInput, CreateVoucherInput, CustomerDetail, DashboardData, DeployRouterSshInput, NetworkAccessProvisionInput, NetworkAccessProvisionResult, Payment, Plan, RecordPaymentInput, Router, RouterInput, Session, User, Voucher } from "@/types/domain";

const users: User[] = [
  { id: "usr_0184", name: "Amara Okafor", email: "amara.okafor@example.com", initials: "AO", plan: "Roam 20 GB", status: "active", usage: 14.2, quota: 20, joinedAt: "Dec 18, 2026" },
  { id: "usr_0183", name: "Luca Moretti", email: "luca.m@example.com", initials: "LM", plan: "Day Pass", status: "active", usage: 1.8, quota: 5, joinedAt: "Dec 18, 2026" },
  { id: "usr_0182", name: "Priya Sharma", email: "priya.sharma@example.com", initials: "PS", plan: "Roam 50 GB", status: "active", usage: 42.6, quota: 50, joinedAt: "Dec 17, 2026" },
  { id: "usr_0181", name: "Noah Williams", email: "noah.w@example.com", initials: "NW", plan: "Roam 20 GB", status: "pending", usage: 0, quota: 20, joinedAt: "Dec 17, 2026" },
];

let vouchers: Voucher[] = [
  { id: "vch_2408", code: "RN7K-4X2P", plan: "Day Pass", value: "$4.00", status: "redeemed", createdAt: "Dec 20, 2026", redeemedBy: "Sofia Andersson" },
  { id: "vch_2407", code: "RN3M-9Q6L", plan: "Roam 20 GB", value: "$18.00", status: "available", createdAt: "Dec 20, 2026" },
];

let routers: Router[] = [
  { id: "rtr_chr", name: "CHR Lab Gateway", site: "Lab · Internal", model: "MikroTik CHR 7.16", address: "10.99.0.2", status: "online", heartbeat: "12 sec ago", clients: 42, platform: "mikrotik-chr", seenAt: Math.floor(Date.now()/1000)-12 },
  { id: "rtr_nbo", name: "Nairobi Central", site: "Nairobi, KE", model: "RB5009UG+S+", address: "10.41.0.1", status: "online", heartbeat: "18 sec ago", clients: 86, platform: "mikrotik-routeros", seenAt: Math.floor(Date.now()/1000)-18 },
  { id: "rtr_lis", name: "Lisbon Hub", site: "Lisbon, PT", model: "hAP ax³", address: "10.22.0.1", status: "warning", heartbeat: "2 min ago", clients: 31, platform: "mikrotik-routeros", seenAt: Math.floor(Date.now()/1000)-120 },
];

let sessions: Session[] = [
  { id: "ses_7021", user: "Amara Okafor", initials: "AO", location: "Nairobi Central", router: "CHR Lab Gateway", ip: "10.99.0.108", startedAt: "09:42:18", duration: "2h 18m", usage: "1.42 GB", status: "active" },
  { id: "ses_7020", user: "Luca Moretti", initials: "LM", location: "Lisbon Hub", router: "Lisbon Hub", ip: "10.22.0.34", startedAt: "10:06:52", duration: "1h 53m", usage: "684 MB", status: "active" },
];

const plans: Plan[] = [
  { id: "plan_day", name: "Day Pass", price: "$4", period: "24 hours", allowance: "5 GB high-speed", subscribers: 184, status: "active" },
  { id: "plan_roam20", name: "Roam 20 GB", price: "$18", period: "30 days", allowance: "20 GB high-speed", subscribers: 326, status: "active" },
];

const activity: Activity[] = [
  { id: "a1", kind: "user", title: "New user registered", detail: "Noah Williams · Nairobi, KE", time: "4 min ago" },
  { id: "a3", kind: "router", title: "Router reconnected", detail: "Lisbon Hub · 10.22.0.1", time: "18 min ago" },
];

const dashboard: DashboardData = {
  metrics: [
    { label: "Active users", value: "1,284", delta: "+8.2%", direction: "up", note: "vs. last 30 days" },
    { label: "Revenue today", value: "$2,840", delta: "+12.6%", direction: "up", note: "vs. yesterday" },
    { label: "Active sessions", value: "223", delta: "−3.1%", direction: "down", note: "vs. 24h average" },
    { label: "Routers online", value: "18 / 20", delta: "90%", direction: "flat", note: "2 need attention" },
  ],
  traffic: [
    { time: "00:00", sessions: 42, bandwidth: 22 }, { time: "06:00", sessions: 46, bandwidth: 25 }, { time: "12:00", sessions: 110, bandwidth: 69 }, { time: "18:00", sessions: 106, bandwidth: 66 },
  ],
  queue: [],
  activity,
};

const pause = () => new Promise<void>((resolve) => setTimeout(resolve, 250));
export const localApi: ApiClient = {
  async getDashboard() { await pause(); return dashboard; },
  async getUsers() { await pause(); return [...users]; },
  async getCustomerDetails(id: string): Promise<CustomerDetail> {
    await pause();
    const u = users.find((x) => x.id === id) ?? users[0];
    return {
      id: u?.id ?? id,
      email: u?.email ?? "—",
      displayName: u?.name ?? "Customer",
      role: "customer",
      activeSubscription: null,
      payments: [],
    };
  },
  async getPayments(): Promise<Payment[]> {
    await pause();
    return [];
  },
  async createUser(input: CreateUserInput) {
    await pause();
    const id = `usr_${Date.now().toString(36)}`;
    users.unshift({
      id,
      name: input.displayName,
      email: input.email,
      initials: input.displayName.split(/\s+/).map((p) => p[0]).join("").slice(0, 2).toUpperCase(),
      plan: "—",
      status: "active",
      usage: 0,
      quota: 0,
      joinedAt: "Just now",
    });
    return { id };
  },
  async recordPayment(_input: RecordPaymentInput) {
    await pause();
    return { paymentId: `pay_${Date.now().toString(36)}` };
  },
  async getVouchers() { await pause(); return [...vouchers]; },
  async createVouchers(input: CreateVoucherInput) { await pause(); const plan = plans.find((i) => i.id === input.plan) ?? plans[0]; const created = Array.from({ length: input.quantity }, (_, index) => ({ id: `vch_${Date.now()}_${index}`, code: `RN${Math.random().toString(36).slice(2, 6).toUpperCase()}-${Math.random().toString(36).slice(2, 6).toUpperCase()}`, plan: plan.name, value: plan.price, status: "available" as const, createdAt: "Dec 21, 2026" })); vouchers = [...created, ...vouchers]; return created; },
  async getPlans() { await pause(); return [...plans]; },
  async createPlan(input: CreatePlanInput) {
    await pause();
    const created: Plan = {
      id: `plan_${Date.now().toString(36)}`,
      name: input.name,
      price: `${input.currency ?? "UGX"} ${(input.priceCents / 100).toLocaleString()}`,
      period: `${Math.round(input.durationSeconds / 3600)}h`,
      allowance: `${(input.dataLimitBytes / 1_073_741_824).toFixed(1)} GB`,
      subscribers: 0,
      status: "active",
    };
    plans.unshift(created);
    return created;
  },
  async updatePlan(id: string, input: CreatePlanInput & { active?: boolean }) {
    await pause();
    const idx = plans.findIndex((p) => p.id === id);
    const updated: Plan = {
      id,
      name: input.name,
      price: `${input.currency ?? "UGX"} ${(input.priceCents / 100).toLocaleString()}`,
      period: `${Math.round(input.durationSeconds / 3600)}h`,
      allowance: "Unlimited",
      subscribers: 0,
      status: input.active === false ? "draft" : "active",
    };
    if (idx >= 0) plans[idx] = updated;
    return updated;
  },
  async deletePlan(id: string) {
    await pause();
    const idx = plans.findIndex((p) => p.id === id);
    if (idx >= 0) plans.splice(idx, 1);
  },
  async getRouters() { await pause(); return [...routers]; },
  async createRouter(input: RouterInput) {
    await pause();
    const id = `rtr_${Date.now().toString(36)}`;
    const router: Router = {
      id,
      name: input.name,
      site: input.site,
      model: input.model || "—",
      address: input.address || "—",
      status: "warning",
      heartbeat: "Waiting for first heartbeat",
      seenAt: 0,
      clients: 0,
      platform: input.platform,
      latitude: input.latitude ?? null,
      longitude: input.longitude ?? null,
      registeredAt: new Date().toISOString(),
    };
    routers = [router, ...routers];
    return router;
  },
  async getRouterBootstrap(routerId: string) {
    await pause();
    return {
      routerId,
      script: `# Local preview script for ${routerId}\n/interface wireguard add name=wg-roamnet listen-port=51820`,
    };
  },
  async deployRouterSsh(input: DeployRouterSshInput) {
    await pause();
    return { routerId: input.routerId, status: "deployed", output: "Local preview SSH deploy simulated" };
  },
  async provisionNetworkAccess(_input: NetworkAccessProvisionInput): Promise<NetworkAccessProvisionResult> {
    throw new Error("Network provisioning requires the live API and connected router agent");
  },
  async getSessions() { await pause(); return [...sessions]; },
  async disconnectSession(id: string) { await pause(); sessions = sessions.filter((s) => s.id !== id); },
};
