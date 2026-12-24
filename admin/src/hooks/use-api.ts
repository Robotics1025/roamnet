"use client";

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/services";
import type { CreatePlanInput, CreateUserInput, CreateVoucherInput, DeployRouterSshInput, NetworkAccessProvisionInput, RecordPaymentInput, RouterInput } from "@/types/domain";

export const queryKeys = {
  dashboard: ["dashboard"] as const,
  users: ["users"] as const,
  payments: ["payments"] as const,
  vouchers: ["vouchers"] as const,
  plans: ["plans"] as const,
  routers: ["routers"] as const,
  sessions: ["sessions"] as const,
};

export const useDashboard = () => useQuery({ queryKey: queryKeys.dashboard, queryFn: () => api.getDashboard() });
export const useUsers = () => useQuery({ queryKey: queryKeys.users, queryFn: () => api.getUsers() });
export const useCustomerDetails = (id: string) =>
  useQuery({ queryKey: ["customer", id], queryFn: () => api.getCustomerDetails(id), enabled: Boolean(id) });
export const usePayments = () => useQuery({ queryKey: queryKeys.payments, queryFn: () => api.getPayments() });
export const useVouchers = () => useQuery({ queryKey: queryKeys.vouchers, queryFn: () => api.getVouchers() });
export const usePlans = () => useQuery({ queryKey: queryKeys.plans, queryFn: () => api.getPlans() });
export const useRouters = () => useQuery({ queryKey: queryKeys.routers, queryFn: () => api.getRouters(), refetchInterval: 15_000 });
export const useSessions = () => useQuery({ queryKey: queryKeys.sessions, queryFn: () => api.getSessions(), refetchInterval: 15_000 });

export function useCreateVouchers() {
  const client = useQueryClient();
  return useMutation({ mutationFn: (input: CreateVoucherInput) => api.createVouchers(input), onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.vouchers }) });
}
export function useCreateUser() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: CreateUserInput) => api.createUser(input),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.users });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
export function useRecordPayment() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: RecordPaymentInput) => api.recordPayment(input),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
      client.invalidateQueries({ queryKey: queryKeys.payments });
    },
  });
}
export function useCreatePlan() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: CreatePlanInput) => api.createPlan(input),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.plans });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
export function useUpdatePlan() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: CreatePlanInput & { active?: boolean } }) => api.updatePlan(id, input),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.plans });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
export function useDeletePlan() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.deletePlan(id),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.plans });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
export function useCreateRouter() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: RouterInput) => api.createRouter(input),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.routers });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
export function useRouterBootstrap(routerId: string | null) {
  return useQuery({
    queryKey: ["router-bootstrap", routerId],
    queryFn: () => api.getRouterBootstrap(routerId!),
    enabled: Boolean(routerId),
  });
}
export function useDeployRouterSsh() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: DeployRouterSshInput) => api.deployRouterSsh(input),
    onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.routers }),
  });
}
export function useProvisionNetworkAccess() {
  return useMutation({ mutationFn: (input: NetworkAccessProvisionInput) => api.provisionNetworkAccess(input) });
}
export function useDisconnectSession() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.disconnectSession(id),
    onSuccess: () => {
      client.invalidateQueries({ queryKey: queryKeys.sessions });
      client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });
}
