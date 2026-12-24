import type { Metadata } from "next";
import { ClerkProvider } from "@clerk/nextjs";
import "./globals.css";
import { Providers } from "@/components/providers";
import { ConsoleShell } from "@/components/console-shell";


export const metadata: Metadata = {
  title: { default: "Roamnet Operator Console", template: "%s · Roamnet" },
  description: "Roamnet operator console: exit nodes, WireGuard tunnels, data bundles and customers.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY);
  const app = (
    <Providers>
      <ConsoleShell>{children}</ConsoleShell>
    </Providers>
  );

  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        <link rel="preconnect" href="https://fonts.googleapis.com" />
        {/* eslint-disable-next-line @next/next/no-page-custom-font */}
        <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap" rel="stylesheet" />
      </head>
      <body className="antialiased">
        {clerkConfigured ? (
          <ClerkProvider
            appearance={{
              options: { unsafe_disableDevelopmentModeWarnings: true },
              variables: {
                colorPrimary: "#E95420",
                colorRing: "#E95420",
                colorBackground: "#16131b",
                colorForeground: "#f4f3f6",
                colorInput: "#1e1a26",
                colorInputForeground: "#f4f3f6",
              },
            }}
          >
            {app}
          </ClerkProvider>
        ) : (
          app
        )}
      </body>
    </html>
  );
}
