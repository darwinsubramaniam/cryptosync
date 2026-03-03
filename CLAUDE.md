# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

CryptoSync is a Tauri 2 desktop application with a React 19 + TypeScript frontend and Rust backend. Package manager is **pnpm**.

## Domain

CryptoSync is a **crypto portfolio tracker** focused on investment tracking. Core goal: show how much an investor has put in (fiat) and what their crypto assets are currently worth (consolidated back to fiat).

### Key Concepts

- **Investor** — an individual, group of people, or company that invests in crypto.
- **On-ramp** — fiat → crypto purchase. Tracks money flowing into the crypto market.
- **Off-ramp** — crypto → fiat withdrawal. Tracks money flowing out of crypto back to fiat.
- **Crypto asset value** — current market value of held crypto, expressed in the investor's fiat currency.
- **Portfolio view** — consolidated view of total invested (on-ramps), total withdrawn (off-ramps), current holdings value, and net P&L.

## Frontend Stack

- **React 19** with TypeScript
- **shadcn/ui** component library (Tailwind CSS based)
- shadcn MCP server configured for component discovery

## Database

- **SurrealDB** — multi-model database for flexible data modelling

## Common Commands

```bash
# Development (launches both Vite dev server and Tauri native window)
pnpm tauri dev

# Frontend only dev server (localhost:1420)
pnpm dev

# Production build (TypeScript compile + Vite bundle + native app)
pnpm build

# Rust-only commands (run from src-tauri/)
cargo build
cargo check
cargo test
```

No test or lint commands are configured for the frontend yet.

## Code Organisation

Follow **feature-based development**. Each feature owns its unique components, hooks, API calls, and types.

```
src/
  features/{feature_name}/          ← feature-specific code
    components/                     ← components unique to this feature
    hooks/                          ← hooks unique to this feature
    api/                            ← API/IPC calls unique to this feature
    types.ts                        ← types unique to this feature
  components/layout/                ← app shell (Sidebar, Header, Footer, AppLayout)
  components/ui/                    ← shared UI primitives (shadcn)
  hooks/                            ← shared hooks used across features
  lib/                              ← shared utilities, helpers, and types
```

**Rules:**
- If a component, hook, or API call is **unique to one feature**, it goes in `src/features/{feature_name}/`.
- If it is **shared across features**, it goes in `src/lib/` or `src/components/ui/`.
- Example: a dashboard-only chart → `src/features/dashboard/components/Chart.tsx`. A reusable date formatter → `src/lib/format.ts`.

## Architecture

**Two-process model:** A Vite-served React frontend communicates with a Rust backend via Tauri's IPC bridge.

- **Frontend (`src/`)** — React 19, TypeScript 5.8, Vite 7. Entry: `src/main.tsx` → `src/App.tsx`.
- **Backend (`src-tauri/src/`)** — Rust. Entry: `main.rs` calls `lib.rs::run()`. Tauri commands are defined in `lib.rs` and registered via `tauri::generate_handler![]`.
- **IPC pattern:** Frontend calls `invoke("command_name", { args })` from `@tauri-apps/api/core` → Rust functions annotated with `#[tauri::command]`.
- **Tauri config:** `src-tauri/tauri.conf.json` defines window properties, build hooks, bundle targets, and app identity (`com.dw3labs.cryptosync`).
- **Permissions:** `src-tauri/capabilities/default.json` controls what the main window can access (currently `core:default` and `opener:default`).

## Key Config

| File | Purpose |
|---|---|
| `vite.config.ts` | Frontend bundler; strict port 1420 for Tauri |
| `src-tauri/tauri.conf.json` | App config, build hooks, window settings |
| `src-tauri/Cargo.toml` | Rust dependencies (tauri, serde, tauri-plugin-opener) |
| `tsconfig.json` | TypeScript strict mode, ES2020 target, bundler module resolution |

## MCP Integration

shadcn MCP server is configured (`.mcp.json`) for component discovery and installation via `npx shadcn@latest`.