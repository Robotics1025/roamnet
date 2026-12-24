# Roamnet Customer Mobile App — Specification & Flutter Plan

## 1. Core Product Rules
- **Duration-Based Unlimited Access:** Customers purchase time windows (e.g., `Quick Hour`, `1 Day Unlimited`, `3 Days Unlimited`, `7 Days Unlimited`, `30 Days Unlimited`). Data is **unlimited** until the purchased duration expires; throughput is governed by the plan's speed limit (`speed_limit_kbps`).
- **Customer-Only App:** Only `customer` accounts use the mobile app (`POST /users` registers customers; `admin` accounts are restricted to the operator console).
- **Zero-Config WireGuard:** Tapping **Connect** calls `POST /vpn/connect`, which selects the healthiest exit router and returns the ready-to-use WireGuard tunnel config and active expiration timestamp.

## 2. Screens & User Flow

### 2.1 Authentication (`Login` & `Create Account`)
- **Login:** Email + password (`POST /auth/login`). Stores `access_token` and `refresh_token` in secure device storage.
- **Register:** Full name, email, and password (`POST /users`), then signs in automatically.
- **Session Refresh:** Automatically refreshes expired access tokens via `POST /auth/refresh`.

### 2.2 Home (VPN Status & Active Duration)
- **Active Package Card:**
  - Displays the active plan name (e.g., `1 Day Unlimited`), an **Unlimited Data** badge, speed tier (e.g., `15 Mbps`), and a live countdown timer (`22h 14m remaining`).
  - If no package is active, displays a prompt with a **Browse Plans** button.
- **One-Tap VPN Connect Button:**
  - **Disconnected state:** Tap to call `POST /vpn/connect` and start the WireGuard tunnel.
  - **Connected state:** Shows **Protected**, assigned exit node name & site (e.g., `Kampala Core 1 · Kampala, UG`), tunnel IP (`10.200.0.x`), and **Disconnect** action.

### 2.3 Duration Plans (`Plans`)
- Fetches sellable duration plans from `GET /plans` (displaying name, price in `UGX`, duration, and speed limit).
- Tapping a plan opens a **Mobile Money Checkout** confirmation sheet (`MTN` / `Airtel` reference) that calls `POST /subscriptions/purchase` and immediately activates the countdown on **Home**.

### 2.4 Account & Receipts (`Account`)
- Displays customer name, email, and active subscription status (`Active` / `No active plan`).
- Lists recent Mobile Money payment receipts (`reference`, `amount`, `status`, `date`).
- Includes Dark / Light theme preference and **Sign out** (clears local tokens).

## 3. Backend API Contract
| Flow | Method & Path | Purpose |
|---|---|---|
| Register | `POST /users` | Create a new customer account |
| Sign in | `POST /auth/login` | Issue JWT access & refresh tokens |
| Refresh token | `POST /auth/refresh` | Rotate access & refresh tokens |
| List plans | `GET /plans` | Fetch active duration plans |
| Purchase plan | `POST /subscriptions/purchase` | Record payment & activate duration subscription |
| Connect VPN | `POST /vpn/connect` | Select healthy exit router & return WireGuard config |

## 4. Proposed Flutter Structure
```text
mobile/
├── lib/
│   ├── main.dart
│   ├── core/          # API client, token storage, theme (amber/orange)
│   ├── features/
│   │   ├── auth/      # Login & registration screens
│   │   ├── home/      # WireGuard connect toggle & live duration countdown
│   │   ├── plans/     # Duration plan list & Mobile Money checkout
│   │   └── account/   # Profile, receipts, theme & sign out
│   └── widgets/       # Shared cards, status tags, buttons
└── pubspec.yaml
```
