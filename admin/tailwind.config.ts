import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: ["class"],
  content: ["./src/**/*.{js,ts,jsx,tsx,mdx}"],
  theme: {
    extend: {
      colors: {
        background: "hsl(var(--background))",
        foreground: "hsl(var(--foreground))",
        primary: "hsl(var(--primary))",
        muted: "hsl(var(--muted))",
        border: "hsl(var(--border))",
        card: "hsl(var(--card))",
      },
      fontFamily: { sans: ["var(--font-geist-sans)", "sans-serif"], mono: ["var(--font-geist-mono)", "monospace"] },
      boxShadow: { panel: "0 1px 2px rgb(18 24 40 / 4%), 0 8px 24px rgb(18 24 40 / 3%)" },
    },
  },
  plugins: [],
};
export default config;
