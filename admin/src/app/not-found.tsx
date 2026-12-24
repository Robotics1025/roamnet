import Link from "next/link";
import { ArrowLeft } from "lucide-react";

export default function NotFound() {
  return (
    <div className="mx-auto max-w-2xl py-16">
      <div className="bg-[#FFFFFF] border border-[#D9D9D9] border-t-2 border-t-[#E95420] rounded-[2px] p-8 sm:p-10">
        <p className="font-mono text-xs uppercase tracking-[0.14em] text-[#666666]">
          HTTP 404 // Route Not Found
        </p>
        <h1 className="mt-2 text-3xl font-light tracking-tight text-[#111111]">
          This control plane route does not exist.
        </h1>
        <p className="mt-3 text-sm text-[#666666] leading-relaxed">
          The page you requested could not be located in the Roamnet Control Plane. Return to the Exit-Node Pool to inspect routers and WireGuard tunnels.
        </p>
        <div className="mt-6">
          <Link
            href="/routers"
            className="inline-flex items-center gap-2 rounded-[2px] bg-[#E95420] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#D14718]"
          >
            <ArrowLeft className="h-4 w-4" />
            Back to Exit Nodes
          </Link>
        </div>
      </div>
    </div>
  );
}
