"use client";

import * as React from "react";
import { ScrollArea as ScrollAreaPrimitive } from "@base-ui/react/scroll-area";
import { cn } from "@/lib/utils";

function ScrollArea({ className, ...props }: ScrollAreaPrimitive.Root.Props) {
  return <ScrollAreaPrimitive.Root data-slot="scroll-area" className={cn("relative w-full overflow-hidden", className)} {...props} />;
}

function ScrollAreaViewport({ className, ...props }: ScrollAreaPrimitive.Viewport.Props) {
  return <ScrollAreaPrimitive.Viewport data-slot="scroll-area-viewport" className={cn("size-full rounded-[inherit]", className)} {...props} />;
}

function ScrollBar({ className, orientation = "vertical", ...props }: ScrollAreaPrimitive.Scrollbar.Props) {
  return <ScrollAreaPrimitive.Scrollbar data-slot="scroll-area-scrollbar" orientation={orientation} className={cn("flex touch-none select-none p-0.5 transition-colors data-[orientation=horizontal]:h-2.5 data-[orientation=horizontal]:flex-col data-[orientation=vertical]:w-2.5", className)} {...props}><ScrollAreaPrimitive.Thumb className="relative flex-1 rounded-full bg-muted-foreground/30" /></ScrollAreaPrimitive.Scrollbar>;
}

export { ScrollArea, ScrollAreaViewport, ScrollBar };
