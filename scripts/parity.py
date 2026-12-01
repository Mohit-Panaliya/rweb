import os
import json
import time
import urllib.request
import urllib.error
from urllib.parse import quote

BASE = os.environ.get("RWEB_BASE", "http://localhost:8455")
results = []


def call(method, path, body=None, token=None, raw=False):
    url = BASE + path
    data = None
    headers = {}
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    if token:
        headers["Authorization"] = "Bearer " + token
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            payload = resp.read()
            return resp.status, (payload if raw else json.loads(payload or b"{}"))
    except urllib.error.HTTPError as e:
        payload = e.read()
        try:
            parsed = payload if raw else json.loads(payload or b"{}")
        except json.JSONDecodeError:
            parsed = payload
        return e.code, parsed


def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else "  <- " + str(detail)[:300]))


def wait_up():
    for _ in range(60):
        try:
            with urllib.request.urlopen(BASE + "/api/health", timeout=2) as r:
                if r.status == 200:
                    return True
        except Exception:
            time.sleep(0.5)
    return False


if not wait_up():
    print("server did not boot")
    raise SystemExit(1)

# ---------------- Health ----------------
st, h = call("GET", "/api/health")
check("health 200", st == 200, st)
check("health fields", all(k in h for k in
      ["status", "version", "pid", "uptime_seconds", "db", "requests", "processes"]), h)
check("health mvcc", h["db"]["journal_mode"].lower() == "mvcc", h["db"])
check("health doctype count", h["db"]["doctypes"] >= 5, h["db"]["doctypes"])
r0 = h["requests"]["total"]
call("GET", "/api/health")
st, h2 = call("GET", "/api/health")
check("health counters increment", h2["requests"]["total"] >= r0 + 2, (r0, h2["requests"]))

# ---------------- Auth ----------------
st, login = call("POST", "/api/auth/login", {"email": "admin@example.com", "password": "admin"})
check("login admin", st == 200 and "token" in login, (st, login))
token = login.get("token")

st, me = call("GET", "/api/auth/me", token=token)
check("me returns email", st == 200 and me.get("email") == "admin@example.com", me)

st, bad = call("POST", "/api/auth/login", {"email": "admin@example.com", "password": "nope"})
check("bad password rejected", st >= 400, (st, bad))
check("bad password envelope", isinstance(bad, dict) and "exc_type" in bad, bad)

st, noauth = call("GET", "/api/resource/Note")
check("no token -> 401", st == 401, st)

st, reg = call("POST", "/api/auth/register",
               {"email": "low@example.com", "password": "lowpass123", "name": "Low User"})
check("register user", st in (200, 201), (st, reg))

st, fl = call("POST", "/api/auth/forgot", {"email": "low@example.com"})
check("forgot mail accepted", st == 200, (st, fl))
st, ml = call("POST", "/api/auth/magic-link", {"email": "low@example.com"})
check("magic-link request accepted", st == 200, (st, ml))

st, lite = call("POST", "/api/auth/login", {"email": "low@example.com", "password": "lowpass123"})
check("low user login", st == 200 and "token" in lite, (st, lite))
low = lite.get("token")

# ---------------- DocType engine ----------------
note = {
    "name": "Note",
    "module": "Test",
    "autoname": "field:title",
    "fields": [
        {"fieldname": "title", "fieldtype": "Data", "label": "Title", "reqd": 1, "in_list_view": 1},
        {"fieldname": "amount", "fieldtype": "Currency", "label": "Amount", "in_list_view": 1},
        {"fieldname": "ratio", "fieldtype": "Float", "label": "Ratio"},
        {"fieldname": "qty", "fieldtype": "Int", "label": "Qty"},
        {"fieldname": "active", "fieldtype": "Check", "label": "Active"},
        {"fieldname": "status", "fieldtype": "Select", "label": "Status", "options": "Open\nClosed"},
        {"fieldname": "due", "fieldtype": "Date", "label": "Due"},
    ],
    "permissions": [
        {"role": "System Manager", "read": 1, "write": 1, "create": 1, "delete": 1},
    ],
}
st, r = call("POST", "/api/doctype", note, token=token)
check("create DocType", st == 200, (st, r))

st, r = call("GET", "/api/doctype", token=token)
items = r if isinstance(r, list) else (r.get("data") or [])
names = [d.get("name") for d in items]
check("list DocTypes includes Note", "Note" in names, names)

st, r = call("GET", "/api/doctype/Note", token=token)
check("read DocType fields", st == 200 and len(r["fields"]) == 7, (st, str(r)[:200]))

# alter: add a field
note2 = json.loads(json.dumps(note))
note2["fields"].append({"fieldname": "remarks", "fieldtype": "Small Text", "label": "Remarks"})
st, r = call("POST", "/api/doctype", note2, token=token)
check("alter DocType adds field", st == 200, (st, str(r)[:200]))
st, r = call("GET", "/api/doctype/Note", token=token)
check("altered field persisted", any(f["fieldname"] == "remarks" for f in r["fields"]), r)

# naming series doctype
inv = {
    "name": "Invoice",
    "module": "Test",
    "autoname": "format:INV-{YYYY}-{#####}",
    "is_submittable": 1,
    "fields": [
        {"fieldname": "customer", "fieldtype": "Data", "label": "Customer", "in_list_view": 1},
        {"fieldname": "total", "fieldtype": "Currency", "label": "Total", "in_list_view": 1},
        {"fieldname": "memo", "fieldtype": "Data", "label": "Memo", "allow_on_submit": 1},
    ],
    "permissions": [
        {"role": "System Manager", "read": 1, "write": 1, "create": 1, "delete": 1,
         "submit": 1, "cancel": 1, "amend": 1},
    ],
}
st, r = call("POST", "/api/doctype", inv, token=token)
check("create submittable DocType", st == 200, (st, r))

# ---------------- Documents ----------------
st, r = call("POST", "/api/resource/Note",
             {"title": "Hello", "amount": 12.5, "ratio": 0.30000000000000004,
              "qty": 3, "active": 1, "status": "Open", "due": "2026-12-31"}, token=token)
check("create doc with field: autoname", st == 200 and r["data"]["name"] == "Hello", (st, str(r)[:300]))
check("create defaults docstatus", r["data"].get("docstatus") == 0, r["data"])

st, dup = call("POST", "/api/resource/Note", {"title": "Hello", "amount": 1}, token=token)
check("duplicate autoname -> 409", st == 409, (st, str(dup)[:200]))
check("duplicate envelope type", isinstance(dup, dict) and dup.get("exc_type") == "DuplicateEntryError", dup)

st, r = call("GET", "/api/resource/Note/Hello", token=token)
check("read doc", st == 200 and r["data"]["amount"] == 12.5, (st, str(r)[:200]))
check("read has audit columns",
      all(k in r["data"] for k in ["owner", "creation", "modified", "modified_by", "idx"]), r["data"])

st, r = call("PUT", "/api/resource/Note/Hello", {"title": "Hello", "amount": 20.25, "qty": 4}, token=token)
check("update doc", st == 200 and r["data"]["amount"] == 20.25, (st, str(r)[:200]))
st, r = call("PATCH", "/api/resource/Note/Hello", {"qty": 5}, token=token)
check("patch doc", st == 200 and r["data"]["qty"] == 5, (st, str(r)[:200]))

st, r = call("GET", "/api/resource/Note/Hello/versions", token=token)
check("versions exist", st == 200 and len(r["data"]) >= 1, (st, str(r)[:300]))

st, r = call("POST", "/api/resource/Note/Hello/rename", {"new_name": "Hello Renamed"}, token=token)
check("rename doc", st == 200 and r["data"]["name"] == "Hello Renamed", (st, str(r)[:200]))
st, r = call("GET", "/api/resource/Note/Hello", token=token)
check("old name gone after rename", st == 404, st)

# validation: missing reqd
st, r = call("POST", "/api/resource/Note", {"amount": 1}, token=token)
check("reqd validation 400", st == 400, (st, str(r)[:200]))
check("validation envelope exc_type", isinstance(r, dict) and r.get("exc_type") == "ValidationError", r)

# unknown doctype
st, r = call("GET", "/api/resource/NoSuchType", token=token)
check("unknown doctype 404", st == 404, st)

# list/filters/count
for i in range(7):
    call("POST", "/api/resource/Note",
         {"title": f"Row {i}", "amount": float(i * 10), "status": "Open" if i % 2 else "Closed"}, token=token)
st, r = call("GET", ('/api/resource/Note?filters=' + quote('[["amount",">",20]]') + '&limit=3&order_by=' + quote('amount desc')), token=token)
check("filters+order+limit", st == 200 and len(r["data"]) == 3, (st, str(r)[:300]))
check("filtered total count", r["total"] == 5, r["total"])

st, r = call("GET", ('/api/resource/Note?filters=' + quote('[["amount",">",20]]') + '&limit_start=1&limit=2&order_by=' + quote('amount desc')), token=token)
check("offset paging", st == 200 and len(r["data"]) == 2, (st, str(r)[:300]))

st, r = call("GET", ('/api/resource/Note?filters=' + quote('[["status","=","Closed"]]') + '&order_by=' + quote('amount desc')), token=token)
check("equality filter", st == 200 and all(d["status"] == "Closed" for d in r["data"]), str(r)[:200])

# lifecycle: submit -> immutable -> allow_on_submit -> cancel -> amend
st, r = call("POST", "/api/resource/Invoice", {"customer": "ACME", "total": 99.5}, token=token)
check("naming series format", st == 200 and r["data"]["name"].startswith("INV-2026-"), (st, str(r)[:200]))
inv_name = r["data"]["name"]
st, r = call("POST", f"/api/resource/Invoice/{inv_name}/submit", token=token)
check("submit doc", st == 200 and r["data"]["docstatus"] == 1, (st, str(r)[:200]))
st, r = call("PUT", f"/api/resource/Invoice/{inv_name}", {"customer": "CHANGED"}, token=token)
check("submitted doc rejects non-allowed edit", st == 400, (st, str(r)[:200]))
st, r = call("PUT", f"/api/resource/Invoice/{inv_name}", {"memo": "allowed"}, token=token)
check("allow_on_submit edit ok", st == 200, (st, str(r)[:200]))
st, r = call("POST", f"/api/resource/Invoice/{inv_name}/cancel", token=token)
check("cancel doc", st == 200 and r["data"]["docstatus"] == 2, (st, str(r)[:200]))
st, r = call("POST", f"/api/resource/Invoice/{inv_name}/amend", token=token)
check("amend creates draft", st == 200 and r["data"]["docstatus"] == 0 and r["data"]["name"] != inv_name,
      (st, str(r)[:200]))

# delete (soft)
renamed = quote("Hello Renamed", safe="")
st, r = call("DELETE", f"/api/resource/Note/{renamed}", token=token)
check("delete doc", st == 200, (st, r))
st, r = call("GET", f"/api/resource/Note/{renamed}", token=token)
check("deleted doc 404", st == 404, st)

# ---------------- Whitelisted methods ----------------
st, r = call("GET", "/api/method/frappe.ping")
check("frappe.ping no auth", st == 200 and r.get("message") == "pong", (st, r))

st, r = call("GET", "/api/method/frappe.auth.get_logged_user", token=token)
check("get_logged_user", st == 200 and r.get("message") == "admin@example.com", (st, r))

st, r = call("GET", "/api/method/frappe.utils.now", token=token)
check("frappe.utils.now", st == 200 and len(str(r.get("message"))) >= 19, (st, r))

st, r = call("GET", "/api/method/frappe.client.get_list?doctype=Note&fields=" + quote('["name","amount"]') + "&limit_page_length=2", token=token)
check("client.get_list", st == 200 and isinstance(r.get("message"), list) and len(r["message"]) <= 2, (st, str(r)[:200]))

st, r = call("GET", '/api/method/frappe.client.get_count?doctype=Note&filters=' + quote('[["amount",">",0]]'), token=token)
check("client.get_count", st == 200 and isinstance(r.get("message"), int), (st, r))

st, r = call("POST", "/api/method/frappe.client.insert",
             {"doc": {"doctype": "Note", "title": "ViaMethod", "amount": 5}}, token=token)
check("client.insert", st == 200 and r["message"]["name"] == "ViaMethod", (st, str(r)[:200]))

st, r = call("POST", "/api/method/frappe.client.get",
             {"doctype": "Note", "name": "ViaMethod"}, token=token)
check("client.get", st == 200 and r["message"]["amount"] == 5, (st, str(r)[:200]))

st, r = call("POST", "/api/method/frappe.client.set_value",
             {"doctype": "Note", "name": "ViaMethod", "fieldname": "amount", "value": 15.5}, token=token)
check("client.set_value single", st == 200 and r["message"]["amount"] == 15.5, (st, str(r)[:200]))

st, r = call("POST", "/api/method/frappe.client.set_value",
             {"doctype": "Note", "name": "ViaMethod",
              "values": {"qty": 9, "status": "Closed"}}, token=token)
check("client.set_value multi", st == 200 and r["message"]["qty"] == 9, (st, str(r)[:200]))

st, r = call("POST", "/api/method/frappe.client.rename_doc",
             {"doctype": "Note", "old_name": "ViaMethod", "new_name": "ViaMethod 2"}, token=token)
check("client.rename_doc", st == 200 and r["message"] == "ViaMethod 2", (st, str(r)[:200]))

st, r = call("POST", "/api/method/frappe.client.delete",
             {"doctype": "Note", "name": "ViaMethod 2"}, token=token)
check("client.delete", st == 200, (st, r))

st, r = call("POST", "/api/method/frappe.client.submit",
             {"doctype": "Invoice", "name": inv_name}, token=token)
check("client.submit on cancelled 400/404", st >= 400, (st, r))

st, r = call("GET", "/api/method/no.such.method", token=token)
check("unknown method 404", st == 404, st)
st, r = call("GET", "/api/method/frappe.client.get", token=token)
check("missing args 400", st == 400, (st, str(r)[:200]))

# ---------------- Permissions ----------------
st, r = call("GET", "/api/resource/Note", token=low)
check("low user denied list (403)", st == 403, (st, str(r)[:200]))
st, r = call("GET", "/api/resource/Note", token=token)
check("admin bypasses perms", st == 200, st)

# ---------------- Desk static ----------------
st, body = call("GET", "/admin/", raw=True)
check("desk serves html", st == 200 and b"<div id=\"app\"" in body, st)
st, r = call("GET", "/admin/api/resource/Note?limit=1", token=token)
check("desk api alias works", st == 200, (st, str(r)[:200]))

failures = [r for r in results if not r[1]]
print()
print(f"{len(results) - len(failures)}/{len(results)} checks passed")
if failures:
    print("FAILED:")
    for name, _, detail in failures:
        print(" -", name, "|", detail)
    raise SystemExit(1)
