import type { ApiClient } from "@/services/api-client";
import type { Activity, CreateVoucherInput, DashboardData, Plan, Router, Session, User, Voucher } from "@/types/domain";

const users: User[] = [
  { id: "usr_0184", name: "Amara Okafor", email: "amara.okafor@example.com", initials: "AO", plan: "Roam 20 GB", status: "active", usage: 14.2, quota: 20, joinedAt: "Dec 18, 2026" },
  { id: "usr_0183", name: "Luca Moretti", email: "luca.m@example.com", initials: "LM", plan: "Day Pass", status: "active", usage: 1.8, quota: 5, joinedAt: "Dec 18, 2026" },
  { id: "usr_0182", name: "Priya Sharma", email: "priya.sharma@example.com", initials: "PS", plan: "Roam 50 GB", status: "active", usage: 42.6, quota: 50, joinedAt: "Dec 17, 2026" },
  { id: "usr_0181", name: "Noah Williams", email: "noah.w@example.com", initials: "NW", plan: "Roam 20 GB", status: "pending", usage: 0, quota: 20, joinedAt: "Dec 17, 2026" },
  { id: "usr_0180", name: "Sofia Andersson", email: "sofia.a@example.com", initials: "SA", plan: "Day Pass", status: "active", usage: 3.2, quota: 5, joinedAt: "Dec 16, 2026" },
  { id: "usr_0179", name: "Mateo Silva", email: "mateo.s@example.com", initials: "MS", plan: "Roam 50 GB", status: "suspended", usage: 8.4, quota: 50, joinedAt: "Dec 15, 2026" },
  { id: "usr_0178", name: "Hana Kim", email: "hana.kim@example.com", initials: "HK", plan: "Roam 20 GB", status: "active", usage: 11.1, quota: 20, joinedAt: "Dec 14, 2026" },
  { id: "usr_0177", name: "Ethan Brooks", email: "ethan.b@example.com", initials: "EB", plan: "Day Pass", status: "active", usage: 2.4, quota: 5, joinedAt: "Dec 13, 2026" },
];

let vouchers: Voucher[] = [
  { id: "vch_2408", code: "RN7K-4X2P", plan: "Day Pass", value: "$4.00", status: "redeemed", createdAt: "Dec 20, 2026", redeemedBy: "Sofia Andersson" },
  { id: "vch_2407", code: "RN3M-9Q6L", plan: "Roam 20 GB", value: "$18.00", status: "available", createdAt: "Dec 20, 2026" },
  { id: "vch_2406", code: "RN8B-2J5D", plan: "Roam 50 GB", value: "$35.00", status: "available", createdAt: "Dec 19, 2026" },
  { id: "vch_2405", code: "RN5C-7W1N", plan: "Day Pass", value: "$4.00", status: "expired", createdAt: "Dec 18, 2026" },
  { id: "vch_2404", code: "RN2F-6H8R", plan: "Roam 20 GB", value: "$18.00", status: "redeemed", createdAt: "Dec 17, 2026", redeemedBy: "Luca Moretti" },
];

const routers: Router[] = [
  { id: "rtr_chr", name: "CHR Lab Gateway", site: "Lab · Internal", model: "MikroTik CHR 7.16", address: "10.99.0.2", status: "online", heartbeat: "12 sec ago", clients: 42 },
  { id: "rtr_nbo", name: "Nairobi Central", site: "Nairobi, KE", model: "RB5009UG+S+", address: "10.41.0.1", status: "online", heartbeat: "18 sec ago", clients: 86 },
  { id: "rtr_lis", name: "Lisbon Hub", site: "Lisbon, PT", model: "hAP ax³", address: "10.22.0.1", status: "warning", heartbeat: "2 min ago", clients: 31 },
  { id: "rtr_bkk", name: "Bangkok Riverside", site: "Bangkok, TH", model: "RB4011iGS+", address: "10.18.0.1", status: "online", heartbeat: "9 sec ago", clients: 64 },
  { id: "rtr_cph", name: "Copenhagen North", site: "Copenhagen, DK", model: "hAP ax²", address: "10.31.0.1", status: "offline", heartbeat: "24 min ago", clients: 0 },
];

let sessions: Session[] = [
  { id: "ses_7021", user: "Amara Okafor", initials: "AO", location: "Nairobi Central", router: "CHR Lab Gateway", ip: "10.99.0.108", startedAt: "09:42:18", duration: "2h 18m", usage: "1.42 GB", status: "active" },
  { id: "ses_7020", user: "Luca Moretti", initials: "LM", location: "Lisbon Hub", router: "Lisbon Hub", ip: "10.22.0.34", startedAt: "10:06:52", duration: "1h 53m", usage: "684 MB", status: "active" },
  { id: "ses_7019", user: "Priya Sharma", initials: "PS", location: "Bangkok Riverside", router: "Bangkok Riverside", ip: "10.18.0.77", startedAt: "10:31:04", duration: "1h 29m", usage: "2.10 GB", status: "active" },
  { id: "ses_7018", user: "Hana Kim", initials: "HK", location: "Nairobi Central", router: "Nairobi Central", ip: "10.41.0.51", startedAt: "11:08:39", duration: "51m", usage: "392 MB", status: "active" },
  { id: "ses_7017", user: "Ethan Brooks", initials: "EB", location: "CHR Lab Gateway", router: "CHR Lab Gateway", ip: "10.99.0.112", startedAt: "11:27:15", duration: "33m", usage: "208 MB", status: "active" },
];

const plans: Plan[] = [
  { id: "plan_day", name: "Day Pass", price: "$4", period: "24 hours", allowance: "5 GB high-speed", subscribers: 184, status: "active" },
  { id: "plan_roam20", name: "Roam 20 GB", price: "$18", period: "30 days", allowance: "20 GB high-speed", subscribers: 326, status: "active" },
  { id: "plan_roam50", name: "Roam 50 GB", price: "$35", period: "30 days", allowance: "50 GB high-speed", subscribers: 92, status: "active" },
  { id: "plan_team", name: "Team Connect", price: "$89", period: "30 days", allowance: "150 GB shared", subscribers: 14, status: "draft" },
];

const activity: Activity[] = [
  { id: "a1", kind: "user", title: "New user registered", detail: "Noah Williams · Nairobi, KE", time: "4 min ago" },
  { id: "a2", kind: "payment", title: "Payment received", detail: "$18.00 · Roam 20 GB", time: "11 min ago" },
  { id: "a3", kind: "router", title: "Router reconnected", detail: "Lisbon Hub · 10.22.0.1", time: "18 min ago" },
  { id: "a4", kind: "voucher", title: "Voucher redeemed", detail: "RN7K-4X2P · Day Pass", time: "24 min ago" },
];

const dashboard: DashboardData = {
  metrics: [
    { label: "Active users", value: "1,284", delta: "+8.2%", direction: "up", note: "vs. last 30 days" },
    { label: "Revenue today", value: "$2,840", delta: "+12.6%", direction: "up", note: "vs. yesterday" },
    { label: "Active sessions", value: "223", delta: "−3.1%", direction: "down", note: "vs. 24h average" },
    { label: "Routers online", value: "18 / 20", delta: "90%", direction: "flat", note: "2 need attention" },
  ],
  traffic: [
    { time: "00:00", sessions: 42, bandwidth: 22 }, { time: "02:00", sessions: 31, bandwidth: 18 }, { time: "04:00", sessions: 28, bandwidth: 16 }, { time: "06:00", sessions: 46, bandwidth: 25 }, { time: "08:00", sessions: 76, bandwidth: 42 }, { time: "10:00", sessions: 91, bandwidth: 58 }, { time: "12:00", sessions: 110, bandwidth: 69 }, { time: "14:00", sessions: 104, bandwidth: 65 }, { time: "16:00", sessions: 128, bandwidth: 81 }, { time: "18:00", sessions: 106, bandwidth: 66 }, { time: "20:00", sessions: 82, bandwidth: 50 }, { time: "22:00", sessions: 58, bandwidth: 34 },
  ],
  queue: [
    { id: "q1", task: "Provision user profile", detail: "Amara Okafor · Router CHR-01", state: "running" },
    { id: "q2", task: "Sync RADIUS attributes", detail: "3 user profiles · Nairobi Central", state: "queued" },
    { id: "q3", task: "Apply bandwidth policy", detail: "Roam 50 GB · 2 subscribers", state: "queued" },
  ],
  activity,
};

const pause = () => new Promise<void>((resolve) => setTimeout(resolve, 350));
export const localApi: ApiClient = {
  async getDashboard() { await pause(); return dashboard; },
  async getUsers() { await pause(); return [...users]; },
  async getVouchers() { await pause(); return [...vouchers]; },
  async createVouchers(input: CreateVoucherInput) {
    await pause();
    const plan = plans.find((item) => item.id === input.plan) ?? plans[0];
    const created = Array.from({ length: input.quantity }, (_, index) => {
      const code = `RN${Math.random().toString(36).slice(2, 6).toUpperCase()}-${Math.random().toString(36).slice(2, 6).toUpperCase()}`;
      return { id: `vch_${Date.now()}_${index}`, code, plan: plan.name, value: plan.price, status: "available" as const, createdAt: "Dec 21, 2026" };
    });
    vouchers = [...created, ...vouchers];
    return created;
  },
  async getPlans() { await pause(); return [...plans]; },
  async getRouters() { await pause(); return [...routers]; },
  async getSessions() { await pause(); return [...sessions]; },
  async disconnectSession(id: string) { await pause(); const found = sessions.some((session) => session.id === id); if (!found) throw new Error("Session not found"); sessions = sessions.filter((session) => session.id !== id); },
};
