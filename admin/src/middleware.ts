import { clerkMiddleware, createRouteMatcher } from "@clerk/nextjs/server";
import { NextResponse } from "next/server";

const isProtectedRoute = createRouteMatcher(["/overview(.*)", "/routers(.*)", "/sessions(.*)", "/bundles(.*)", "/customers(.*)", "/income(.*)", "/profile(.*)", "/settings(.*)", "/help(.*)"]);
const isPublicRoute = createRouteMatcher(["/login(.*)", "/sign-in(.*)", "/sign-up(.*)", "/_not-found"]);
const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY);

export default clerkConfigured
  ? clerkMiddleware(async (auth, request) => {
      if (isProtectedRoute(request) && !isPublicRoute(request)) {
        await auth.protect({
          unauthenticatedUrl: new URL("/login", request.url).toString(),
        });
      }
    })
  : () => NextResponse.next();

export const config = { matcher: ["/((?!_next|[^?]*\\.(?:html?|css|js(?!on)|jpe?g|png|gif|svg|ttf|woff2?|ico|csv|docx?|xlsx?|zip|webmanifest)).*)"] };
