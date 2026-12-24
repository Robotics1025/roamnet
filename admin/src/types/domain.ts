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
  /** Unix seconds when last heartbeat/status was seen, when available. */
  seenAt?: number;
  clients: number;
  /** Platform identifier reported/configured (e.g. mikrotik-chr, mikrotik-routeros). */
  platform?: string;
  maxPeers?: number;
  activePeers?: number;
  bandwidthMbps?: number;
  wanUp?: boolean;
  tunnelUp?: boolean;
  cpuPercent?: number;
  latitude?: number | null;
  longitude?: number | null;
  registeredAt?: string;
  notes?: string;
}

export interface RouterInput {
  name: string;
  site: string;
  model: string;
  address: string;
  platform?: string;
  maxPeers?: number;
  bandwidthMbps?: number;
  latitude?: number | null;
  longitude?: number | null;
}

export interface RouterBootstrap {
  routerId: string;
  script: string;
}

export interface NetworkAccessProvisionInput {
  routerId: string;
  userId: string;
  subscriptionId: string;
  hotspotUsername: string;
  hotspotPassword: string;
  hotspotProfile: string;
  queueTarget: string;
  queueMaxLimit: string;
}

export interface NetworkAccessProvisionResult {
  routerId: string;
  status: string;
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
  priceCents?: number;
  currency?: string;
  durationSeconds?: number;
  speedLimitKbps?: number;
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

export interface CreatePlanInput {
  name: string;
  priceCents: number;
  currency?: string;
  dataLimitBytes: number;
  durationSeconds: number;
  speedLimitKbps: number;
}

export interface CreateUserInput {
  email: string;
  displayName: string;
  password: string;
}

export interface RecordPaymentInput {
  userId: string;
  amountCents: number;
  currency: string;
  reference: string;
}

export interface DeployRouterSshInput {
  routerId: string;
  host: string;
  port?: number;
  username: string;
  password?: string;
  privateKey?: string;
  script?: string;
}

export interface DeployRouterSshResult {
  routerId: string;
  status: string;
  output: string;
}

export interface Payment {
  id: string;
  userId: string;
  amountCents: number;
  currency: string;
  reference: string;
  status: string;
  recordedAt: string;
}

export interface CustomerDetail {
  id: string;
  email: string;
  displayName: string;
  role: string;
  activeSubscription: {
    subscriptionId: string;
    planId: string;
    planName: string | null;
    durationSeconds: number | null;
    expiresAt: string;
    status: string;
  } | null;
  payments: Payment[];
}
