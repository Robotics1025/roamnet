export type Status = "active" | "pending" | "suspended" | "expired" | "online" | "offline" | "warning";

export interface User {
  id: string;
  name: string;
  email: string;
  initials: string;
  plan: string;
  status: "active" | "pending" | "suspended";
  usage: number;
  quota: number;
  joinedAt: string;
}

export interface Voucher {
  id: string;
  code: string;
  plan: string;
  value: string;
  status: "redeemed" | "available" | "expired";
  createdAt: string;
  redeemedBy?: string;
}

export interface Router {
  id: string;
  name: string;
  site: string;
  model: string;
  address: string;
  status: "online" | "offline" | "warning";
  heartbeat: string;
  clients: number;
}

export interface Session {
  id: string;
  user: string;
  initials: string;
  location: string;
  router: string;
  ip: string;
  startedAt: string;
  duration: string;
  usage: string;
  status: "active";
}

export interface Plan {
  id: string;
  name: string;
  price: string;
  period: string;
  allowance: string;
  subscribers: number;
  status: "active" | "draft";
}

export interface Activity {
  id: string;
  kind: "user" | "payment" | "router" | "voucher";
  title: string;
  detail: string;
  time: string;
}

export interface Metric {
  label: string;
  value: string;
  delta: string;
  direction: "up" | "down" | "flat";
  note: string;
}

export interface DashboardData {
  metrics: Metric[];
  traffic: { time: string; sessions: number; bandwidth: number }[];
  queue: { id: string; task: string; detail: string; state: "queued" | "running" }[];
  activity: Activity[];
}

export interface CreateVoucherInput {
  plan: string;
  quantity: number;
}
