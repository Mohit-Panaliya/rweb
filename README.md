# rweb — Frappe-style single-binary web framework in Rust

**rweb** is a minimal-resource, single-binary web framework built on [Loco](https://loco.rs) (Rust) with embedded [Turso](https://turso.tech) (SQLite-compatible, no external DB server). It reproduces Frappe's **DocType metadata model**: doctypes are data, tables are created/migrated at runtime, no recompilation needed for schema changes.

## What it is

- **Single binary** — backend + admin UI + embedded database. No external DB server.
- **Dual database boundary**: Loco's `ctx.db` (SQLite, for auth/internals) + Turso (for user doctypes). Never cross silently.
- **Dynamic DocType engine**: create DocTypes at runtime → tables auto-created/migrated → generic CRUD. 78 DocField + 94 DocType + 24 DocPerm properties, 40+ field types.
- **Permission enforcement**: DocPerm + roles, "Administrator" bypass, "All" implicit role, field masking by permlevel, Link validation.
- **Polished admin UI**: Frappe-styled Desk at `/admin`, real buttons, DocType management, site creation, deployment info.
- **Multi-tenancy**: per-site databases under `sites/`, site selection.
- **No Rust recompilation** for doctype/field/schema changes — everything is data-driven.

## Architecture

```
Loco App (src/app.rs)
├── ctx.db  (Sea-ORM SQLite — auth, users, internals)   [framework layer]
└── TursoDb (src/turso_db.rs — embedded Turso, WAL)    [doctype data layer]
    └── shared_store → TursoDb + DocTypeRegistry

Doctype engine (src/doctype.rs)
├── DocType { name, fields, permissions, ... }
├── Field { fieldname, fieldtype, reqd, unique, default, options, permlevel, ... }
├── FieldType { Data, Text, Int, Float, Decimal, Checkbox, Date, Select, Link, Table, ... }
└── table_name() → dt_<slug>; CREATE TABLE + ALTER TABLE ADD COLUMN at runtime

Service (src/service.rs)
├── validate / coerce / create / get / list / update / delete(soft) / restore / permanent_delete
└── uses raw Turso SQL, quoted identifiers, parameterized values

Permissions (src/permissions.rs)
└── has_permission / mask_document / read_permlevel

Controllers
├── /api/auth/*            (scaffold auth: login/register/refresh)
├── /api/health            (health check)
├── /api/doctype           (list/save/get/delete DocTypes)
├── /api/document/{dt}     (list/create/get/update/delete documents)
├── /api/site              (list/create/delete sites)
└── /admin                 (polished Desk UI)

Admin UI (admin.html + src/admin.rs)
└── login · DocTypes · Sites · Settings/Deployment · real buttons
```

## API

### DocType
```
GET    /api/doctype                 list all DocTypes
GET    /api/doctype/{name}          get one
POST   /api/doctype                 create/update {name, fields[], permissions[]}
DELETE /api/doctype/{name}          delete DocType
```

### Document
```
GET    /api/document/{doctype}      list
POST   /api/document/{doctype}      create
GET    /api/document/{doctype}/{id} read
PATCH  /api/document/{doctype}/{id} update
PUT    /api/document/{doctype}/{id} update
DELETE /api/document/{doctype}/{id} soft-delete
```

### Site
```
GET    /api/site                    list sites
POST   /api/site                    create site {name}
DELETE /api/site/{name}             delete site
```

### Auth (scaffold)
```
POST /api/auth/login     {email, password} → {token}
POST /api/auth/register  {email, password, name}
GET  /api/auth/me
```

## Running

```bash
cargo build
cargo run                    # or: rweb-cli start
# visit http://localhost:5150/admin
```

## Deployment

**Single binary + embedded DB. No external DB server required.**

### Release build
```bash
cargo build --release
./target/release/rweb-cli start
```

### Docker
```dockerfile
FROM rust:1.84 AS build
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/rweb-cli /usr/local/bin/rweb
COPY --from=build /app/config /app/config
COPY --from=build /app/admin.html /app/admin.html
COPY --from=build /app/migration /app/migration
WORKDIR /app
RUN mkdir -p data sites
EXPOSE 5150
CMD ["rweb", "start"]
```
```bash
docker build -t rweb .
docker run -p 5150:5150 -v rweb-data:/app/data rweb
```

### systemd
```ini
[Unit]
Description=rweb
After=network.target

[Service]
Type=simple
User=rweb
WorkingDirectory=/opt/rweb
ExecStart=/opt/rweb/rweb-cli start
Restart=always
Environment=RWEB_ENV=production

[Install]
WantedBy=multi-user.target
```

### Environment
- `RWEB_ENV` — `development` | `production` | `test`
- `RWEB_SITE` — active site name (multi-tenancy)
- `LOCO_CONFIG` — override config path
- DB path configured in `config/*.yaml`

## Source layout

```
src/
├── app.rs            Hooks wiring: after_context (TursoDb + registry), initializers, routes
├── doctype.rs        DocType / Field / FieldType / DocPerm / Document + table mgmt + seeds
├── service.rs        CRUD: validate, coerce, create/get/list/update/delete/restore
├── permissions.rs    has_permission, mask_document, read_permlevel
├── turso_db.rs       TursoDb: connect, execute, query, last_insert_id, cacheflush
├── shared.rs         turso_db(ctx), registry(ctx)
├── admin.rs          /admin serving admin.html
├── frontend.rs       / → /admin redirect
├── controllers/
│   ├── auth.rs       scaffold auth
│   ├── health.rs     /api/health
│   ├── doctype.rs    /api/doctype
│   ├── document.rs   /api/document
│   └── site.rs       /api/site
├── initializers/doctype.rs   DocTypeInitializer: seed, _doctypes, _versions, _series, user_roles
├── models/           Sea-ORM users model (framework layer)
└── ...
admin.html            polished Frappe-styled Desk UI
migration/            Sea-ORM migrations (framework DB only)
config/               Loco YAML config
```

## Key design decisions

- **Reuse concept, don't port**: not porting frappe-rs. Runtime doctypes → dynamic tables → generic CRUD. No pybridge, no desk SPA rebuild, no bench CLI parity.
- **Dual DB**: Loco `ctx.db` for framework/auth; Turso for user doctypes. Never cross silently.
- **MVCC opt-in, WAL default.** No SeaORM in the doctype data path; raw Turso SQL.
- **Soft delete** (trash) + restore + permanent delete. `_versions` table for change history. `_series` naming series.
- **Minimal resource**: no external services, lazy/modular, single binary. No recompilation for schema changes.

## Context for contributors / agents

This app was rebuilt from a Loco scaffold. The full history of design decisions, bug fixes, and Frappe parity analysis lives in `AGENTS.md` at `AGENTS.md` in this repo (and the broader project log in the parent `AGENTS.md`). Key proven patterns:

- `Document` derefs to `BTreeMap<String, Value>`; iterate `.iter()`.
- `DocTypeRegistry` uses `RwLock<HashMap>`; `.read()/.write().unwrap()`.
- `TursoDb` is `Clone` (Arc conn); `conn.cacheflush()` after every mutation.
- `sql_type()` is on `FieldType`, not `Field`. `FieldType::Checkbox`, not `Check`.
- `not_nullable` field on `Field`. `quote_ident` every identifier.
- Human field names `^[A-Za-z][A-Za-z0-9_ ]{0,63}$`; SQL-quoted.
- Turso (libsql fork) needs `conn.cacheflush()`. `params_from_iter`.
- `PRAGMA table_info` to migrate columns; `ALTER TABLE ADD COLUMN`.
- Error reading order: `message`, `error`, `description`, `_server_messages`.
- Page JS in Frappe needs `clear-cache`; here it's pure REST + admin.html.
