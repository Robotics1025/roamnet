import type { CreateVoucherInput, DashboardData, Plan, Router, Session, User, Voucher } from "@/types/domain";

export interface ApiClient {
  getDashboard(): Promise<DashboardData>;
  getUsers(): Promise<User[]>;
  getVouchers(): Promise<Voucher[]>;
  createVouchers(input: CreateVoucherInput): Promise<Voucher[]>;
  getPlans(): Promise<Plan[]>;
  getRouters(): Promise<Router[]>;
  getSessions(): Promise<Session[]>;
  disconnectSession(id: string): Promise<void>;
}
