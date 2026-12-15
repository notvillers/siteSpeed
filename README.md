# siteSpeed

Periodically measures HTTP response time for a target URL, stores results in SQLite, and serves a small dashboard.

## Setup

Create a `.env` file (or copy `.env.example`):

```
TARGET_URL=https://example.com
PORT=3000
TITLE=siteSpeed
INTERVAL_SECONDS=60
DATABASE_DIR=data
```

Only `TARGET_URL` is required.

## Run

```
cargo run
```

Dashboard: `http://localhost:3000`

Run from the repository root (`static/` and `DATABASE_DIR` are relative to the
working directory). Set `RUST_LOG=info` to log each measurement.

## Endpoints

- `GET /api/data` — last 200 measurements as JSON (`id`, `timestamp`, `first_byte`, `total`)
- `GET /api/data_simple` — measurements from the last 24 hours, only `timestamp` and `total`, newest first (smaller payload)
- `GET /title` — page title
- `GET /metrics` — Prometheus metrics (`first_byte_seconds` histogram)

Times are in seconds. A failed or timed-out request is recorded as `60` for both values.
