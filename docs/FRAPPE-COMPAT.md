# Frappe compatibility map

What a Frappe DocType brings with it, how rweb covers it today, and which gap
task closes it. Status: ✅ done · 🟡 partial · ❌ missing.

Task IDs refer to the project plan (the working task list).

## DocType engine

| Frappe feature | rweb today | Gap |
| --- | --- | --- |
| DocType JSON (fields, options, child tables) | ✅ runtime registry | — |
| `tab<DocType>` tables, auto schema sync | ✅ initializer + ALTER sync | — |
| naming series (`.YYYY.`/`{token}`/`#` runs, hash, prompt) | ✅ `naming.rs` | — |
| Standard columns + child table columns | ✅ | — |
| `owner/creation/modified/modified_by/docstatus/idx` | ✅ | — |
| Submit / cancel / amend | ✅ | — |
| Rename doc (with series, `allow_rename` default) | ✅ | — |
| Duplicate name → `DuplicateEntryError` (409) | ✅ | — |
| Version history (tabVersion) | ✅ endpoint + Desk tab | — |
| Single DocTypes (tabSingles) | 🟡 save/get endpoints | Desk page for singles |
| Link field validation on save | 🟡 fetch linked value used | enforce existence + `Link` filters |
| `fetch_from` | 🟡 field parsed | apply on save/validate |
| `depends_on` / `mandatory_depends_on` | 🟡 parsed | Desk conditional rendering + server check |
| Defaults, `reqd`, `unique`, read-only | ✅ validated in engine | — |
| Numeric precision, currency formatting | ✅ Desk + list formatting | — |
| Permissions: role / permlevel / if_owner | 🟡 base checks | field-level (permlevel) filtering, #32 |
| User permissions (row-level) | ❌ | #32 |
| Doc shares | ❌ | #32 |
| Role profiles | ❌ | #32 |
| Comments / tags / assignments / feed | ❌ | #37 |
| Attachments (File DocType) | ❌ | #36 |
| Workflow states & actions | ❌ | #43 |
| Duplicate / bulk edit | ❌ | #43 |
| Hooks: `doc_events`, server scripts | ❌ (plumbing only) | #28 → #42 |
| Client scripts / custom HTML | ❌ | #28 (later) |
| Print formats, letter head, PDF | ❌ | #38 |
| Query reports / report builder | ❌ | #38 |
| Data import/export (CSV) | ❌ | #38 |
| Global search | 🟡 Desk client-side DocType search | #39 |
| Saved filters | ❌ | #39 |
| Translations / date-time formats | ❌ | later |
| Custom Fields / Property Setters | ❌ | later |
| Multi-tenancy (sites) | ❌ intentional (single site per binary) | later, optional |

## Framework services (outside the DocType, but required by one)

| Frappe service | rweb today | Gap |
| --- | --- | --- |
| Auth: session (`sid`) + CSRF | 🟡 JWT only | #31 |
| Auth: API key/secret (`token k:s`) | ❌ | #31 |
| Session list / revoke | ❌ | #31 |
| Password policy, change, reset | 🟡 reset via Loco mailer, no change endpoint | #18 |
| Users & roles management | 🟡 Loco users + `__rweb_user_roles` | tabUser mirror + Desk users page, #32 |
| Cache (`frappe.cache`, bootinfo) | ❌ | #33 |
| Background jobs (RQ queues) | 🟡 Loco worker (download only) | #34 |
| Scheduler (cron, Scheduled Job Type) | ❌ | #34 |
| Email queue & templates | 🟡 Loco mailer | #35 |
| Notifications (share/mention/assignment) | ❌ | #35 |
| File storage & serving | ❌ | #36 |
| Realtime (socket.io → SSE) | ❌ | #40 |
| Error log / Activity log / Access log | ❌ | #41 |
| Rate limiting | ❌ | #41 (with CSRF) |
| Backup / restore | 🟡 `db:backup` | restore + bench mapping, #41 |
| Bench CLI (migrate, console, set-config) | 🟡 `start`, `task`, db tasks | #41 |
| Health & metrics | ✅ `/api/health`: version, pid, uptime, db status, request counters | full adds supervised process counts |
| Web forms / portal / website | 🟡 static web variant | later |
| Fixtures sync | 🟡 boot-time import | export side, #38 |

## Loco building blocks → Frappe equivalents

| Loco | Frappe / bench | rweb usage |
| --- | --- | --- |
| `boot` / `after_context` | site init | opens Turso, registers shared stores |
| `initializers` | `bench migrate` (DocTypes) | syncs DocType tables |
| `routes` / controllers | `frappe.app` routes | `/api/resource`, `/api/method`, `/api/auth`, Desk |
| `middlewares` | werkzeug middlewares / site filters | Frappe error envelope middleware |
| Auth (JWT) | sessions + CSRF + API keys | JWT done; #31 adds Frappe parity |
| `Task` registry | `bench` commands | `user:create`, `db:backup/checkpoint/vacuum` |
| `Queue` workers | RQ workers | download worker; #34 generalizes |
| Mailers | `frappe.sendmail` | Loco SMTP mailer; #35 queues it |
| `shared_store` | site cache / boot | Turso handle, registry, process manager |
| Config (env vars) | `common_site_config.json` | `RWEB_*` envs documented in README |
| Migrations (SeaORM) | `bench migrate` (app schema) | auth/user tables; DocType DDL is runtime |
| Embedded `web/dist` | assets build + service worker-free desk | via `include_dir`, no runtime Node |

## What stays different by design

* **No rebuild for DocType changes.** Frappe needs `bench migrate` + asset build
  for some things; rweb syncs tables online.
* **One process, one file.** No MariaDB, Redis cache, Redis queue, socket.io or
  Node/esbuild at runtime — Turso + SSE + in-process workers replace them.
* **No Python runtime.** Server scripts run in embedded QuickJS (#28/#42).
* **Desk is the same stack as Frappe** (Vue 3 + Vite + Tailwind 3 + frappe-ui)
  and is compiled at build time only.
