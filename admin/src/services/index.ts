import { liveApi } from "@/services/live-api";
import { localApi } from "@/services/local-api";
import type { ApiClient } from "@/services/api-client";

// REST/live is the production default. The local adapter is opt-in only.
export const api: ApiClient = process.env.NEXT_PUBLIC_API_MODE === "local" ? localApi : liveApi;
export const apiMode = process.env.NEXT_PUBLIC_API_MODE === "local" ? "local" : "live";
