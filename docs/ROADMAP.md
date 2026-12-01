# Roadmap

Remaining work, in execution order. Task numbers match the working task list
and the gap references in [FRAPPE-COMPAT.md](FRAPPE-COMPAT.md).

Status: ✅ done · 🔄 in progress · ⬜ not started

## Verification harness

| Tool | Covers |
| --- | --- |
| `scripts/smoke.sh` | boots a throwaway DB, exercises auth, `/api/method` matrix, concurrency |
| `scripts/parity.py` | 64-check Frappe parity sweep against a running server (health, auth, DocType engine, full document lifecycle, methods, permissions, Desk) |

Run parity against a fresh instance:

```bash
RWEB_DB=target/e2e/rweb.db PORT=8455 ./target/debug/rweb-cli.exe start &
python scripts/parity.py        # RWEB_BASE=http://localhost:8455 by default
```

## Phase 1 — Frappe parity sweep fixes ✅

Closed by the parity harness: duplicate autoname → `409 DuplicateEntryError`,
`allow_rename` defaulting to allowed, REST list returning every field,
`{#####}` / `.YYYY.` naming tokens, `frappe.client.set_value(values=…)`,
`frappe.client.rename_doc` returning the new name.

## Phase 2 — Accounts & sessions (Frappe framework basics)

| # | Goal | Scope |
| --- | --- | --- |
| 18 | ⬜ Password change endpoint + Desk page | `frappe.core.doctype.user.user.change_password` parity, policy checks |
| 31 | ⬜ Sessions & CSRF parity | `sid` cookie sessions, CSRF tokens, API key/secret (`token k:s`), session list/revoke |
| 32 | ⬜ User & permission model | `tabUser` mirror, user permissions (row-level), doc shares, role profiles, permlevel field filtering, Desk users page |

## Phase 3 — Runtime services a DocType expects

| # | Goal | Scope |
| --- | --- | --- |
| 33 | ⬜ Cache subsystem | `frappe.cache.*`, bootinfo payload, invalidation, hit/miss stats |
| 34 | ⬜ Background jobs & scheduler | persistent queue, cron / Scheduled Job Type, job logs, retries |
| 35 | ⬜ Email parity | Email Queue doctype, templates, notifications (share/mention/assignment) |
| 36 | ⬜ Files & attachments | upload, private/public serving, File DocType, desk attach control |
| 40 | ⬜ Realtime via SSE | live doc updates + notifications replacing socket.io |
| 37 | ⬜ Comments, tags, assignments, shares & timeline | feed API + Desk timeline tab |
| 39 | ⬜ Global search | search endpoint + Desk palette, saved filters |
| 43 | ⬜ Workflow states/actions, duplicate, bulk edit | workflow engine, list bulk edit, doc duplicate |
| 38 | ⬜ Reports, print formats, CSV | query report doctype, print/PDF path, import/export |
| 28 | ⬜ Embedded QuickJS | JS runtime for server methods + client scripts |
| 42 | ⬜ QuickJS hooks | `doc_events`, `*_validate`/`on_submit` hooks, whitelisted server methods |

## Phase 4 — Operations & performance

| # | Goal | Scope |
| --- | --- | --- |
| 41 | ⬜ Bench-parity CLI | `restore`, `console`, `set-config`, `logs`, error/activity/access logs, rate limiting |
| 26 | ⬜ Bench harness | boot time, schema create, insert throughput, list latency baselines |
| 44 | ⬜ Trim idle RSS | pool/cache/stack tuning, memory budgets in CI |
| 27 | ⬜ Size budgets | web variant < 1 MB, lite/full binary targets |

## Phase 5 — Crate architecture & build speed

| # | Goal | Scope |
| --- | --- | --- |
| 19 | ⬜ Split `rweb-core` | DocType model, registry, naming |
| 20 | ⬜ Split `rweb-engine` | document service, permissions, versions |
| 21 | ⬜ Split `rweb-api` | controllers; thin Loco shell on top |
| 22 | ⬜ Fast build profile | lld-link + reduced debuginfo (fixes the Windows PDB link failures) |
| 23 | ⬜ `xtask` | dev/build/test/smoke workflows without shell scripts |
| 24 | ⬜ sccache + baselines | measured build-time numbers |
| 25 | ⬜ GitHub Actions CI | lint, build matrix (web/lite/full), smoke + parity on Linux |

## Phase 6 — Docs & release

| # | Goal | Scope |
| --- | --- | --- |
| 29 | ⬜ Docs: quickstart + compat matrix refresh | README quickstart, Docker image, release notes |
| — | ⬜ Release matrix | signed binaries per platform, checksums |

## Non-goals

Multi-tenancy (one binary = one site), Python runtime, Redis/MariaDB, Node at
runtime. DocType changes never require a rebuild — that property is preserved
by every phase above.
