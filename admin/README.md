# RoamNet Admin

Next.js App Router operations console for the RoamNet Wi-Fi roaming and billing platform.

## Run locally

```sh
cp .env.example .env.local
npm install
npm run dev
```

The default `NEXT_PUBLIC_API_MODE=live` uses the REST API adapter configured by `NEXT_PUBLIC_API_BASE_URL`. Set it to `local` only when deliberately using the in-memory local fallback. Clerk is enabled only when both `NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY` and `CLERK_SECRET_KEY` are configured; without them the console remains available through its local operator-access fallback.

## Routes

`/dashboard`, `/users`, `/vouchers`, `/subscriptions`, `/routers`, `/sessions`, `/settings`, and `/login`.
