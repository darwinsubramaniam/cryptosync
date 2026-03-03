# CryptoSync

A desktop crypto portfolio tracker that gives investors a clear picture of their positions — how much fiat has gone in (on-ramp), how much has come out (off-ramp), and what their crypto holdings are currently worth.

Built for individuals, groups, and companies who want a straightforward way to track crypto investments without relying on cloud services.

## Features

- **On-ramp tracking** — Record fiat-to-crypto purchases
- **Off-ramp tracking** — Record crypto-to-fiat withdrawals
- **Portfolio valuation** — See current crypto asset values consolidated in your fiat currency
- **P&L overview** — Net gain/loss across your entire portfolio
- **Multi-investor support** — Track portfolios for individuals, groups, or companies

## Tech Stack

| Layer | Technology |
|---|---|
| **Desktop runtime** | [Tauri 2](https://v2.tauri.app/) — lightweight native shell with Rust backend |
| **Frontend** | [React 19](https://react.dev/) + TypeScript |
| **UI components** | [shadcn/ui](https://ui.shadcn.com/) + Tailwind CSS |
| **Database** | [SurrealDB](https://surrealdb.com/) — multi-model database for flexible data modelling |
| **Bundler** | [Vite 7](https://vite.dev/) |
| **Package manager** | pnpm |

## Development

```bash
# Install dependencies
pnpm install

# Launch dev mode (Vite dev server + Tauri native window)
pnpm tauri dev

# Frontend only dev server (localhost:1420)
pnpm dev

# Production build
pnpm build
```

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
