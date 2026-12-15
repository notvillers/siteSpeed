# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

siteSpeed is a small Rust/Axum service that periodically measures HTTP response
time (time-to-first-byte and total time) against a single configured target
URL, stores results in SQLite, and serves them to a static Chart.js dashboard.
It also exposes a Prometheus metrics endpoint.

## Commands

```bash
cargo build              # build
cargo run                # run (reads .env, listens on PORT, default 3000)
cargo build --release    # release build
cargo check              # fast type-check without producing a binary
cargo clippy             # lint (recent commits have been clippy cleanups)
```

There is no test suite in this repo currently.

- Crate uses `edition = "2024"`, so it needs Rust 1.85 or newer.
- Run from the repo root: both `static/` (served at `/`) and `DATABASE_DIR`
  are resolved relative to the current working directory.
- Logging uses `tracing` with `EnvFilter::from_default_env()`. With `RUST_LOG`
  unset only errors are shown; set `RUST_LOG=info` to see per-measurement
  logs. Startup info (DB path, port) is printed with `println!` regardless.

## Configuration

Copy `.env.example` to `.env`. Configuration is loaded via `dotenvy` by
`Config::from_env()` in `src/config.rs`:

- `TARGET_URL` — required, the URL probed on each monitor tick. No default;
  `Config::from_env()` panics (`.unwrap()`) if it's missing.
- `PORT` — default `3000` (binds `0.0.0.0`).
- `TITLE` — default `siteSpeed`, shown in the dashboard header (`GET /title`).
- `INTERVAL_SECONDS` — default `60`, sleep between measurements.
- `DATABASE_DIR` — default `data`, directory where `speed.db` (SQLite) is created.

## Architecture

`main.rs` wires everything together: loads `Config`, creates
`<DATABASE_DIR>/speed.db` (and its directory) if missing, connects a
`SqlitePool`, runs `db::init_db`, spawns the background monitor task, then
builds and serves the Axum router with graceful Ctrl-C shutdown.

- `src/monitor.rs` — `start_monitor` spawns a loop that calls
  `run_single_measurement` then sleeps `config.interval` seconds (so the real
  cadence is interval + request duration). "First byte" is the time until
  `reqwest`'s `send()` resolves (response headers received); "total" includes
  reading the body. Both are capped at 60s via `tokio::time::timeout`. On
  request error or timeout it records `60.0`/`60.0` as sentinel values, so a
  60s data point means "failed", not necessarily "slow".
- `src/db.rs` — SQLite via `sqlx` with runtime (non-macro) queries, so no
  `DATABASE_URL` is needed at compile time. No migrations framework: the single
  table `measurements(id, timestamp, first_byte, total)` is created inline with
  `CREATE TABLE IF NOT EXISTS` in `init_db`; schema changes must be done there
  by hand. `get_last` returns the most recent N rows, newest first. DB errors
  `.unwrap()` (panic) rather than propagate.
- `src/metrics.rs` — Prometheus `FIRST_BYTE_HISTOGRAM` (`once_cell` static,
  created with `register_histogram!` into the default registry), observed in
  the monitor on successful requests only. `/metrics` renders
  `prometheus::gather()`. New metrics must be registered with the default
  registry (e.g. `register_*!` macros) or they won't appear; `main.rs` forces
  the lazy static at startup so it's listed even before a successful request.
  Default buckets top out at 10s.
- `src/routes.rs` — Axum router with the bare `SqlitePool` as state.
  Routes: `GET /api/data` (last 200 measurements as JSON),
  `GET /api/data_simple` (rolling last 24h by `timestamp`, not a row limit;
  only `timestamp` and `total`, newest first, for low-bandwidth clients;
  filtered/sorted via SQLite `julianday()` since timestamps are stored as
  RFC3339 TEXT), `GET /metrics`,
  `GET /title` (calls `Config::from_env()` per request, re-reading `.env`, so
  title changes apply without restart), and `ServeDir("static")` nested at `/`.
- `src/config.rs` — `Config` is `Clone` and is cloned into the monitor task.
- `src/state.rs` — empty and not declared as a module in `main.rs`.
- `static/index.html` — single-file dashboard (vanilla JS + Chart.js from the
  jsDelivr CDN) that fetches `/title` and `/api/data` and re-renders the line
  chart every 60s.

## Data/runtime layout

SQLite DB lives at `<DATABASE_DIR>/speed.db` (default `data/speed.db`).
`data/`, `*.db`, and `.env` are gitignored.
