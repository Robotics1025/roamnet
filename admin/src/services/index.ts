import { liveApi } from "@/services/live-api";
import { mockApi } from "@/services/mock-api";
import type { ApiClient } from "@/services/api-client";

export const api: ApiClient = process.env.NEXT_PUBLIC_API_MODE === "live" ? liveApi : mockApi;
export const apiMode = process.env.NEXT_PUBLIC_API_MODE === "live" ? "live" : "mock";
