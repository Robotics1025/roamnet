import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import { ClerkProvider } from "@clerk/nextjs";
import "./globals.css";
import { Providers } from "@/components/providers";
import { ConsoleShell } from "@/components/layout/console-shell";

const geist = Geist({ subsets: ["latin"], variable: "--font-geist-sans" });
const geistMono = Geist_Mono({ subsets: ["latin"], variable: "--font-geist-mono" });
export const metadata: Metadata = {
  title: { default: "RoamNet Control", template: "%s · RoamNet Control" },
  description: "RoamNet network operations console",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  const content = <html lang="en"><body className={`${geist.variable} ${geistMono.variable} font-sans antialiased`}><Providers><ConsoleShell>{children}</ConsoleShell></Providers></body></html>;
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY);
  return clerkConfigured ? <ClerkProvider>{content}</ClerkProvider> : content;
}
