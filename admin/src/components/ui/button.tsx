import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/lib/utils";

type Variant = "primary" | "secondary" | "ghost" | "danger";
export function Button({ className, variant = "secondary", ...props }: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
  const variants: Record<Variant, string> = {
    primary: "bg-[#3156c8] text-white hover:bg-[#2447b1] shadow-sm",
    secondary: "border border-[#dfe2e8] bg-white text-[#30394b] hover:bg-[#f7f8fa]",
    ghost: "text-[#5d6678] hover:bg-[#f1f3f6] hover:text-[#192235]",
    danger: "bg-[#fff2f1] text-[#c03f34] hover:bg-[#ffe7e4]",
  };
  return <button className={cn("inline-flex h-9 items-center justify-center gap-2 rounded-md px-3 text-[12px] font-semibold transition-colors disabled:pointer-events-none disabled:opacity-50", variants[variant], className)} {...props} />;
}
