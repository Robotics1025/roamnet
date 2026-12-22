import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  reactStrictMode: true,
  async rewrites() {
    const apiBase = process.env.NEXT_PUBLIC_API_BASE_URL ?? "http://127.0.0.1:8081";
    return [{ source: "/backend/:path*", destination: `${apiBase.replace(/\/$/, "")}/:path*` }];
  },
};
export default nextConfig;
