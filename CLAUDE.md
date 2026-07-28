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
cargo check               # fast type-check without producing a binary
```

There is no test suite in this repo currently.

## Configuration

Configuration is loaded from a `.env` file (via `dotenvy`) by `Config::from_env()`
in `src/config.rs`:

- `TARGET_URL` — required, the URL that gets probed on each monitor tick.
- `PORT` — default `3000`.
- `TITLE` — default `siteSpeed`, shown in the dashboard header (`GET /title`).
- `INTERVAL_SECONDS` — default `60`, delay between measurements.
- `DATABASE_DIR` — default `data`, directory where `speed.db` (SQLite) is created.

`TARGET_URL` has no default and `Config::from_env()` will panic (`.unwrap()`) if
it's missing.

## Architecture

Request flow: `main.rs` wires everything together — it loads `Config`, ensures
the SQLite DB file/directory exist, runs `db::init_db`, spawns the background
monitor task, then builds and serves the Axum router.

- `src/config.rs` — env-based `Config` struct, cloned into both the monitor
  task and (redundantly, per-request) `routes::get_title`.
- `src/monitor.rs` — background loop (`start_monitor`, spawned via
  `tokio::spawn`) that calls `run_single_measurement` on a `config.interval`
  cadence. Each measurement times the HTTP GET to `TARGET_URL` with a hard
  60s timeout; on success it records first-byte/total time, on error or
  timeout it records `60.0`/`60.0` as sentinel values. Also pushes first-byte
  time into the Prometheus histogram in `metrics.rs`.
- `src/db.rs` — SQLite access via `sqlx` (no migrations framework; schema is
  created inline with `CREATE TABLE IF NOT EXISTS` in `init_db`). One table,
  `measurements(id, timestamp, first_byte, total)`. `get_last` returns the
  most recent N rows, newest first.
- `src/metrics.rs` — Prometheus integration (`once_cell` static
  `FIRST_BYTE_HISTOGRAM`), rendered as text at `/metrics`.
- `src/routes.rs` — Axum router. Routes: `GET /api/data` (last 200
  measurements as JSON), `GET /metrics` (Prometheus text), `GET /title`
  (plain-text page title, re-reads `.env` on every call), and static file
  serving of `static/` at `/`. Note: the router's actual `with_state` is the
  bare `SqlitePool`, not the `AppState` struct also defined in this file
  (`AppState` is currently unused).
- `static/index.html` — single-file dashboard (vanilla JS + Chart.js from a
  CDN) that fetches `/title` and `/api/data` and renders a line chart of
  first-byte/total times.
- `src/state.rs` — currently empty.

## Data/runtime layout

- SQLite DB lives at `<DATABASE_DIR>/speed.db` (default `data/speed.db`),
  created on startup if missing. `data/`, `*.db`, and `.env` are gitignored.
