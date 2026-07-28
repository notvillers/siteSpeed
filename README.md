# siteSpeed

Periodically measures HTTP response time for a target URL, stores results in SQLite, and serves a small dashboard.

## Setup

Create a `.env` file:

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

## Endpoints

- `GET /api/data` — last 200 measurements as JSON
- `GET /title` — page title
- `GET /metrics` — Prometheus metrics
