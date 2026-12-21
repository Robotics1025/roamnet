# RoamNet Admin

Next.js App Router operations console for the RoamNet Wi-Fi roaming and billing platform.

## Run locally

```sh
cp .env.example .env.local
npm install
npm run dev
```

The default `NEXT_PUBLIC_API_MODE=mock` uses in-memory demo data. For REST mode, set it to `live` and configure `NEXT_PUBLIC_API_BASE_URL`. Clerk is enabled only when both `NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY` and `CLERK_SECRET_KEY` are configured; without them the console uses a clearly marked local demo session.

## Routes

`/dashboard`, `/users`, `/vouchers`, `/subscriptions`, `/routers`, `/sessions`, `/settings`, and `/login`.
