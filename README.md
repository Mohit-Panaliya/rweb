# rweb

A Frappe-compatible, single-binary web framework on **Rust + Loco + Turso (MVCC)**.
DocTypes are runtime data: define one in the Desk UI and you get a table, an API,
and CRUD — **no recompile, no rebuild, no migrations to write**.

## Three build variants

One source tree, three cargo features. Pick the footprint you need.

| Variant | Build | Size | What you get |
| --- | --- | --- | --- |
| **Web** | `cargo build -p rweb-web --profile tiny` | ~0.27 MB | Standalone static site host. Serves `RWEB_WEB_ROOT`, ETag/304, SPA fallback. No DB, no tokio. |
| **Lite** | `cargo build --no-default-features --features lite` | single binary | CRUD + embedded Desk. Auth/roles, DocType builder, REST API. No process supervisor, no background workers. |
| **Full** | `cargo build` (default `full`) | single binary | Everything in Lite plus the dev process supervisor (`/api/dev/processes`), background workers, and web-UI start/stop of child services. |

```bash
# web site host — point it at a folder of static files
cargo build -p rweb-web --profile tiny
PORT=8080 RWEB_WEB_ROOT=./sites/acme ./target/tiny/rweb-web

# lite — CRUD + backend UI
cargo build --no-default-features --features lite
RWEB_DB=data/rweb.db ./target/debug/rweb-cli start

# full — everything, default
RWEB_DB=data/rweb.db ./target/debug/rweb-cli start
```

`[profile.tiny]` keeps `opt-level = "z"`, LTO, `panic = "abort"`, stripped.

## What you get

- **DocType engine, Frappe-shaped.** Same DocType JSON (`fields`, `permissions`,
  `naming`, `istable`), `tab<DocType>` tables, standard columns
  (`name`, `owner`, `creation`, `modified`, `modified_by`, `docstatus`, `idx`),
  child tables, `tabSeries`, `tabSingles`, `tabVersion`.
- **autoname / naming series** (`hash`, `field:...`, `format:...`, `series`).
- **docstatus lifecycle**: submit → cancel → amend, with `allow_on_submit` rules.
- **Permissions**: roles, `permlevel` field access, `if_owner`; Administrator and
  System Manager bypass.
- **Change history** in `tabVersion` (who changed what, when).
- **Desk UIs.** `/desk` vendors frappe/frappe at a pinned commit (v16
  shell/workspace architecture) and builds it with Frappe's esbuild pipeline; it
  serves `desk.html` with a v16 `frappe.boot` payload (`workspaces.pages`,
  `module_sidebars`, `canonical_shell`, `docs`, …) plus the REST v2 +
  `/api/method` endpoints `desk.js`/`db.js`/`form` call. `/admin` serves rweb's
  own Vue 3 desk — headless components on Reka UI (Select, Dialog, DropdownMenu,
  Checkbox), vue-sonner toasts and the Espresso token set from the frappe-ui
  Tailwind preset — embedded in the binary.
- **Real transactions.** The forked `sea-orm-turso` adapter runs a connection pool
  over MVCC (`PRAGMA journal_mode='mvcc'`, `BEGIN CONCURRENT`), flushes on commit,
  and exposes `is_retryable` for write-conflict retries.
- **Zero rebuild.** Every schema change is data. Restart-free.

## How it compares

A Frappe bench at minimum runs gunicorn, background workers, a scheduler,
socket.io, two Redis instances and MariaDB — around 400 MB per Frappe's own
sizing guidance, before the database. rweb is one process and one file:

| Runtime | Processes | Idle memory | Boot to first response |
| --- | --- | --- | --- |
| rweb full | 1 | 42 MB | 0.3 s warm / 1.6 s cold |
| rweb lite | 1 | 31 MB | 0.3 s warm |
| rweb-web (tiny) | 1 | 4.3 MB | < 50 ms |
| Node 24 plain http (hello world) | 1 | 41 MB | 0.2 s |
| Express 5 (hello world) | 1 | 47 MB | 1.7 s |
| Frappe bench (min workers) | 6–7 | ~400 MB + MariaDB | tens of seconds |

Measured on this machine with [`scripts/measure.sh`](scripts/measure.sh); full
method, caveats and sources in [docs/STACK-COMPARISON.md](docs/STACK-COMPARISON.md).

Feature-by-feature coverage versus Frappe — DocType engine, sessions, users,
cache, jobs, email, files, reports, hooks — with the task that closes each gap
lives in [docs/FRAPPE-COMPAT.md](docs/FRAPPE-COMPAT.md).

## Running

```bash
cargo run                       # default full variant
# or
./target/debug/rweb-cli start
# Desk (Frappe's own frontend): http://localhost:5150/desk
# rweb Desk (Reka UI):            http://localhost:5150/admin
```

First boot seeds `admin@example.com` / `admin` (override with
`RWEB_ADMIN_EMAIL` / `RWEB_ADMIN_PASSWORD`; a warning is printed for the default).

Windows note: debug builds need a large stack for the router futures; the binary
already spawns a 32 MB thread with 8 MB tokio worker stacks, so just run it.

## HTTP API

All of these are also served under `/admin/api/...` for the embedded Desk.

### Auth — `/api/auth`
```
POST /register      {email, password, name}
GET  /verify/{token}
POST /login         {email, password} → {token}
POST /forgot        {email}
POST /reset         {token, password}
GET  /current       (aliased /me)   Authorization: Bearer <token>
POST /magic-link    {email}
GET  /magic-link/{token}
POST /resend-verification-mail {email}
```

### Health — `/api/health`
```
GET /api/health
```
No auth. Reports `status`, `version`, `pid`, `uptime_seconds`, `db` (path, bytes, pool size, journal mode, DocType count), `requests` (total and 4xx/5xx errors), and — full variant only — `processes` (tracked/running dev processes).

### DocType metadata — `/api/doctype`
```
GET    /            list all DocTypes
POST   /            create or update a DocType {name, fields, permissions, naming, ...}
GET    /{name}      read one
DELETE /{name}      drop
```
Saving a DocType creates/alters its table immediately (quote-aware cache invalidation
on DDL, so `ALTER TABLE` from DocType sync works at runtime).

### Documents — `/api/resource/{doctype}`
```
GET    /{doctype}                 list (?filters=&limit=&offset=&order_by=)
POST   /{doctype}                 create  (autoname applied)
GET    /{doctype}/{name}          read
PUT    /{doctype}/{name}          update  (PATCH too)
DELETE /{doctype}/{name}          soft-delete
POST   /{doctype}/{name}/submit   submit  (docstatus 0→1)
POST   /{doctype}/{name}/cancel   cancel  (1→2)
POST   /{doctype}/{name}/amend    amend   (2→new draft 0)
POST   /{doctype}/{name}/rename   {new_name}
GET    /{doctype}/{name}/versions change history
```

### Whitelisted methods — `/api/method/{method}` (Frappe-style)
`GET` or `POST`, args via query string or JSON body. Responses are `{"message": ...}`.
```
frappe.ping                     → "pong"                (no auth)
frappe.auth.get_logged_user     → email
frappe.utils.now                → "YYYY-MM-DD HH:MM:SS"
frappe.client.get_list          ?doctype=&fields=&filters=&limit_start=&limit_page_length=
frappe.client.get_count         ?doctype=&filters=
frappe.client.get               ?doctype=&name=
frappe.client.insert            {"doc": {...}}
frappe.client.set_value         {"doctype","name","fieldname","value"}
frappe.client.submit / cancel   ?doctype=&name=
frappe.client.rename_doc        {"doctype","old_name","new_name"}
frappe.client.delete            {"doctype","name"}
```

### Dev processes — `/api/dev` (full variant only)
Gated to Administrator / System Manager; disable with `RWEB_PROCESS_CONTROL=off`.
```
GET    /processes              list (pid, status, exit_code, started_at, log tail)
POST   /processes              {id, command, cwd?} start a child process
POST   /processes/{id}/stop    stop the tree
GET    /processes/{id}/logs    log buffer (last 2000 lines)
DELETE /processes/{id}         forget entry
```
This is how you start/stop the rest of a full-stack app (Vite, workers, site builds)
from the backend UI, without a terminal. The Desk has a **Dev** page for exactly this:
start a command, watch streamed logs, stop the process tree, remove the entry.

## Environment

| Variable | Default | Purpose |
| --- | --- | --- |
| `RWEB_DB` | `data/rweb.db` | Turso database file |
| `RWEB_DB_POOL` | `4` | Turso connection pool size (each connection carries its own page cache) |
| `RWEB_CACHE_ENTRIES` | `4096` | `frappe.cache` entry cap before LRU-ish eviction |
| `RWEB_ADMIN_EMAIL` / `RWEB_ADMIN_PASSWORD` | `admin@example.com` / `admin` | Seed admin |
| `RWEB_WORKDIR` | cwd | Base directory for dev processes |
| `RWEB_PROCESS_CONTROL` | on | Set `off` to disable the process supervisor |
| `RWEB_SCHEDULER` | on | Set `off` to disable the cron/queue tick |
| `RWEB_MAIL_DIR` | — | File outbox for `Email Queue` sends |
| `RWEB_RATE_LIMIT` / `RWEB_RATE_LIMIT_WINDOW` | off | Requests per sliding window per client |
| `RWEB_WEB_ROOT` | — | `rweb-web` only: directory to serve |
| `RWEB_WEB_SPA` | off | `rweb-web` only: SPA fallback to `index.html` |
| `RWEB_WEB_BINDING` / `PORT` | `0.0.0.0` / `8080` | `rweb-web` only |

Loco config (`config/*.yaml`) holds framework/auth DB settings; set `PORT`,
`LOG_LEVEL`, `LOCO_CONFIG` as usual.

## Database maintenance

Turso is one file plus MVCC sidecars; these tasks are the `bench backup`-style
operations, run offline (stop the server first):

```bash
# flush dirty pages, copy the db (+ -wal/-log sidecars) to a snapshot
./target/debug/rweb-cli task db:backup to:backups/2026-12-01.db
# restore = point the server at the snapshot
RWEB_DB=backups/2026-12-01.db ./target/debug/rweb-cli start

# flush pages, report journal mode, try to truncate the WAL
./target/debug/rweb-cli task db:checkpoint

# rebuild the file and drop free pages (Turso gates VACUUM as experimental)
RWEB_DB_EXPERIMENTAL_VACUUM=1 ./target/debug/rweb-cli task db:vacuum
```

`db:backup` refuses to overwrite an existing file. Restart the server after
`db:vacuum` so pooled connections reopen the rebuilt file.

## Source layout

```
src/
├── app.rs               Hooks: after_context (TursoDb + registry + ProcessManager), routes, workers
├── doctype.rs           DocType / DocField / DocPerm / FieldType / Document
├── document_service.rs  validated CRUD: validate_and_coerce, create/get/list/update/delete, lifecycle
├── permissions.rs       access()/check(): role + permlevel + if_owner
├── naming.rs            autoname, naming series (tabSeries)
├── turso_db.rs          TursoDb: connect, execute, query, pool, path
├── admin.rs             embeds web/dist, serves /admin (SPA fallback)
├── frontend.rs          / → /admin redirect, API 404s, catch-all
├── devtools.rs          [full] process supervisor + log buffers
├── controllers/
│   ├── auth.rs          /api/auth/* (Loco JWT)
│   ├── health.rs        /api/health
│   ├── doctype.rs       /api/doctype
│   └── resource.rs      /api/resource/{doctype}
├── initializers/doctype.rs  bootstrap tables, seed DocTypes, ensure_admin
├── workers/             [full] background download worker
└── ...

crates/
├── sea-orm-turso/       SeaORM adapter for Turso: MVCC, pool, transactions, retry hint
└── rweb-web/            tiny static site host (tiny_http, std only)

desk/                    vendored frappe/frappe frontend (pinned SHA) + esbuild bundles;
                         sites/assets is served at /assets, desk.html at /desk
web/                     rweb Desk SPA (Vue 3 + Reka UI, built into web/dist, served at /admin)
migration/               SeaORM migrations (framework DB only)
config/                  Loco YAML config
docs/                    Frappe compatibility map, stack comparison
scripts/                 verification harness: parity.py, smoke.sh, cli.sh,
                         ratelimit.sh, variants.sh, memory.sh, sizes.sh, bench.sh
```

## Verification

Every run is checked end to end; the harness is plain bash + Python stdlib:

```bash
python scripts/parity.py    # 296-check Frappe parity sweep (running server on :8455)
bash scripts/smoke.sh       # boot, auth, /api/method matrix, concurrency
bash scripts/cli.sh         # db:console/backup/restore/checkpoint, config, logs
bash scripts/ratelimit.sh   # 429 envelope + Retry-After under RWEB_RATE_LIMIT
bash scripts/variants.sh    # lite / full / rweb-web all serve the Desk
bash scripts/memory.sh      # idle/warm RSS budgets
bash scripts/sizes.sh       # Desk bundle and binary size budgets
bash scripts/bench.sh       # boot, schema create, insert throughput, list latency
```

## Design decisions

- **DocTypes are data, not code.** Runtime schema changes are DDL at save time.
  No codegen, no rebuild, no restart.
- **Two databases, never crossed silently.** Loco `ctx.db` (SeaORM) holds users
  and framework auth. Turso holds user DocType data (raw SQL, no SeaORM in the
  hot path). MVCC is opt-in with WAL fallback.
- **Transactions that mean it.** Commit/rollback are real; dropped transactions
  roll back off the hot path. `BEGIN CONCURRENT` lets readers and writers overlap.
- **One binary.** Desk bundle is `include_dir!`-ed. Embedded DB. No external
  services required for Lite; Full adds only a supervised child-process runner.
- **Small by default.** The web variant doesn't link tokio at all; the tiny profile
  targets <1 MB so a marketing site costs almost nothing to host.

## Known gaps

- Embedded QuickJS runs server scripts and hooks, but the `frappe.db.*` /
  `frappe.model.*` shims and server-side query helpers are still landing.
- `PRAGMA foreign_keys` and link-field integrity checks are advisory (validation
  at write time, not enforced constraints).
- Password change / reset mail delivery uses the scaffolded Loco mailers; SMTP
  needs configuring in `config/`.
