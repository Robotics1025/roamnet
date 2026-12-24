import type { CreatePlanInput, CreateUserInput, CreateVoucherInput, CustomerDetail, DashboardData, DeployRouterSshInput, DeployRouterSshResult, NetworkAccessProvisionInput, NetworkAccessProvisionResult, Payment, Plan, RecordPaymentInput, Router, RouterBootstrap, RouterInput, Session, User, Voucher } from "@/types/domain";

export interface ApiClient {
  getDashboard(): Promise<DashboardData>;
  getUsers(): Promise<User[]>;
  getCustomerDetails(id: string): Promise<CustomerDetail>;
  getPayments(): Promise<Payment[]>;
  createUser(input: CreateUserInput): Promise<{ id: string }>;
  recordPayment(input: RecordPaymentInput): Promise<{ paymentId: string }>;
  getVouchers(): Promise<Voucher[]>;
  createVouchers(input: CreateVoucherInput): Promise<Voucher[]>;
  getPlans(): Promise<Plan[]>;
  createPlan(input: CreatePlanInput): Promise<Plan>;
  updatePlan(id: string, input: CreatePlanInput & { active?: boolean }): Promise<Plan>;
  deletePlan(id: string): Promise<void>;
  getRouters(): Promise<Router[]>;
  createRouter(input: RouterInput): Promise<Router>;
  getRouterBootstrap(routerId: string): Promise<RouterBootstrap>;
  deployRouterSsh(input: DeployRouterSshInput): Promise<DeployRouterSshResult>;
  provisionNetworkAccess(input: NetworkAccessProvisionInput): Promise<NetworkAccessProvisionResult>;
  getSessions(): Promise<Session[]>;
  disconnectSession(id: string): Promise<void>;
}
