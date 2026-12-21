"use client";

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/services";
import type { CreateVoucherInput } from "@/types/domain";

export const queryKeys = {
  dashboard: ["dashboard"] as const,
  users: ["users"] as const,
  vouchers: ["vouchers"] as const,
  plans: ["plans"] as const,
  routers: ["routers"] as const,
  sessions: ["sessions"] as const,
};

export const useDashboard = () => useQuery({ queryKey: queryKeys.dashboard, queryFn: () => api.getDashboard() });
export const useUsers = () => useQuery({ queryKey: queryKeys.users, queryFn: () => api.getUsers() });
export const useVouchers = () => useQuery({ queryKey: queryKeys.vouchers, queryFn: () => api.getVouchers() });
export const usePlans = () => useQuery({ queryKey: queryKeys.plans, queryFn: () => api.getPlans() });
export const useRouters = () => useQuery({ queryKey: queryKeys.routers, queryFn: () => api.getRouters() });
export const useSessions = () => useQuery({ queryKey: queryKeys.sessions, queryFn: () => api.getSessions() });

export function useCreateVouchers() {
  const client = useQueryClient();
  return useMutation({ mutationFn: (input: CreateVoucherInput) => api.createVouchers(input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.vouchers }) });
}
export function useDisconnectSession() {
  const client = useQueryClient();
  return useMutation({ mutationFn: (id: string) => api.disconnectSession(id), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.sessions }) });
}
