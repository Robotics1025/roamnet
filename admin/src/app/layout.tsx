import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import { ClerkProvider } from "@clerk/nextjs";
import { shadcn } from "@clerk/ui/themes";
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
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY);
  const app = <Providers><ConsoleShell>{children}</ConsoleShell></Providers>;
  return (
    <html lang="en">
      <body className={`${geist.variable} ${geistMono.variable} font-sans antialiased`}>
        {clerkConfigured ? (
          <ClerkProvider appearance={{
            theme: shadcn,
            options: {
              unsafe_disableDevelopmentModeWarnings: true,
            },
            variables: {
              colorPrimary: "#3156c8",
              colorRing: "#3156c8",
              colorBackground: "#ffffff",
              colorForeground: "#20293b",
              colorInput: "#dfe3e8",
              colorInputForeground: "#20293b",
              colorMuted: "#f4f5f7",
              colorMutedForeground: "#667085",
            },
            elements: {
              cardBox: "border border-[#dfe3e8] shadow-sm rounded-lg",
              card: "rounded-lg",
              socialButtonsBlockButton: "h-10 px-4 py-2 rounded-md border border-[#dfe3e8]",
              formFieldInput: "h-10 px-3 py-2 rounded-md border-[#dfe3e8]",
              formButtonPrimary: "h-10 px-4 py-2 rounded-md border border-[#3156c8] !bg-[#3156c8] !text-white hover:!bg-[#244aaf]",
              footer: "hidden",
            },
          }}>{app}</ClerkProvider>
        ) : app}
      </body>
    </html>
  );
}
