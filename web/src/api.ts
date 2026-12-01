import { clearToken, getToken, setUser } from './auth'

/* ------------------------------------------------------------------ */
/* Types                                                               */
/* ------------------------------------------------------------------ */

export type Flag = 0 | 1 | boolean | string | null | undefined

export interface DocField {
  fieldname: string
  fieldtype: string
  label?: string
  options?: string
  reqd?: Flag
  unique?: Flag
  default?: unknown
  permlevel?: number
  in_list_view?: Flag
  read_only?: Flag
  hidden?: Flag
  depends_on?: string
  mandatory_depends_on?: string
  fetch_from?: string
  description?: string
  placeholder?: string
  columns?: Flag
  allow_on_submit?: Flag
  non_negative?: Flag
  in_standard_filter?: Flag
  precision?: string | number
}

export interface DocPerm {
  role: string
  permlevel?: number
  read?: Flag
  write?: Flag
  create?: Flag
  delete?: Flag
  submit?: Flag
  cancel?: Flag
  amend?: Flag
  if_owner?: Flag
  share?: Flag
  report?: Flag
  export?: Flag
  print?: Flag
  email?: Flag
}

export interface DocType {
  name: string
  module?: string
  label?: string
  description?: string
  istable?: Flag
  issingle?: Flag
  is_submittable?: Flag
  autoname?: string
  naming_series?: string
  title_field?: string
  search_fields?: string
  sort_field?: string
  sort_order?: string
  allow_rename?: Flag
  track_changes?: Flag
  custom?: Flag
  fields: DocField[]
  permissions?: DocPerm[]
  [key: string]: unknown
}

export interface Doc {
  name?: string
  owner?: string
  creation?: string
  modified?: string
  modified_by?: string
  docstatus?: number
  idx?: number
  doctype?: string
  amended_from?: string
  [key: string]: unknown
}

export interface Version {
  name: string
  owner?: string
  creation?: string
  data?: string | Record<string, unknown> | null
}

export interface UserResponse {
  pid: string
  name: string
  email: string
  roles?: string[]
}

export interface LoginResponse {
  token: string
  pid: string
  name: string
  is_verified?: boolean
}

/* ------------------------------------------------------------------ */
/* Errors                                                              */
/* ------------------------------------------------------------------ */

export class ApiError extends Error {
  status: number
  constructor(message: string, status: number) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

/**
 * Pull a human message out of the many shapes a Loco/Frappe backend may emit:
 *   { error: { message } } | { message } | { error: "text" } | { errors: [...] } | plain text
 */
export function extractError(body: unknown, status: number): string {
  const fallback = `Request failed (HTTP ${status})`
  if (body == null) return status === 0 ? 'Network error: could not reach the server' : fallback

  if (typeof body === 'string') {
    const text = body.trim()
    if (!text) return fallback
    // Loco plain-text errors sometimes look like `{"message":"..."}`; try JSON.
    if (text.startsWith('{') || text.startsWith('[')) {
      try {
        return extractError(JSON.parse(text), status)
      } catch {
        return text
      }
    }
    return text
  }

  if (typeof body !== 'object') return String(body) || fallback
  const obj = body as Record<string, unknown>

  const err = obj.error ?? obj.errors
  if (typeof err === 'string' && err.trim()) return err.trim()
  if (Array.isArray(err) && err.length) {
    const first = err[0]
    if (typeof first === 'string') return first
    if (first && typeof first === 'object') {
      const f = first as Record<string, unknown>
      const m = f.message ?? f.msg ?? f.error ?? f.detail
      if (typeof m === 'string' && m) return m
    }
  }
  if (err && typeof err === 'object') {
    const e = err as Record<string, unknown>
    for (const key of ['message', 'msg', 'error', 'reason', 'detail', 'description']) {
      if (typeof e[key] === 'string' && (e[key] as string).trim()) return e[key] as string
    }
  }

  const candidates = ['message', 'msg', 'description', 'detail', 'error_message', 'reason']
  for (const key of candidates) {
    const v = obj[key]
    if (typeof v === 'string' && v.trim()) return v.trim()
  }

  if (typeof obj.title === 'string' && obj.title.trim()) return obj.title.trim()
  return fallback
}

/* ------------------------------------------------------------------ */
/* Core request                                                        */
/* ------------------------------------------------------------------ */

let redirecting = false

function redirectToLogin() {
  if (redirecting) return
  redirecting = true
  clearToken()
  setUser(null)
  // Full reload keeps router state simple and guarantees a clean shell.
  const base = import.meta.env.BASE_URL || '/admin/'
  window.location.assign(`${base}login`.replace(/([^:]\/)\/+/g, '$1'))
}

interface RequestOptions {
  method?: string
  body?: unknown
  query?: Record<string, string | number | boolean | undefined | null>
  /** suppress the automatic redirect to /login on 401 */
  noRedirect?: boolean
}

function buildUrl(path: string, query?: RequestOptions['query']): string {
  const base = (import.meta.env.BASE_URL || '/admin/').replace(/\/$/, '')
  let url = `${base}${path.startsWith('/') ? '' : '/'}${path}`
  if (query) {
    const params = new URLSearchParams()
    for (const [k, v] of Object.entries(query)) {
      if (v === undefined || v === null || v === '') continue
      params.append(k, String(v))
    }
    const qs = params.toString()
    if (qs) url += (url.includes('?') ? '&' : '?') + qs
  }
  return url
}

async function request<T>(path: string, opts: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = { Accept: 'application/json' }
  const token = getToken()
  if (token) headers['Authorization'] = `Bearer ${token}`
  let body: BodyInit | undefined
  if (opts.body !== undefined) {
    headers['Content-Type'] = 'application/json'
    body = JSON.stringify(opts.body)
  }

  let res: Response
  try {
    res = await fetch(buildUrl(path, opts.query), {
      method: opts.method || 'GET',
      headers,
      body,
    })
  } catch (e) {
    throw new ApiError(
      e instanceof Error ? `Network error: ${e.message}` : 'Network error',
      0,
    )
  }

  const rawText = await res.text()
  let parsed: unknown = null
  if (rawText) {
    try {
      parsed = JSON.parse(rawText)
    } catch {
      parsed = rawText
    }
  }

  if (res.status === 401) {
    if (!opts.noRedirect) redirectToLogin()
    throw new ApiError(extractError(parsed, 401) || 'Unauthorized', 401)
  }

  if (!res.ok) {
    throw new ApiError(extractError(parsed, res.status), res.status)
  }

  return parsed as T
}

/** Some endpoints may wrap payloads in {data: ...}; unwrap defensively. */
function unwrap<T>(payload: unknown): T {
  if (payload && typeof payload === 'object' && !Array.isArray(payload)) {
    const obj = payload as Record<string, unknown>
    if ('data' in obj && Object.keys(obj).length <= 2 && !('name' in obj)) {
      return obj.data as T
    }
  }
  return payload as T
}

/* ------------------------------------------------------------------ */
/* Auth                                                                */
/* ------------------------------------------------------------------ */

export async function login(email: string, password: string): Promise<LoginResponse> {
  const res = await request<LoginResponse>('/api/auth/login', {
    method: 'POST',
    body: { email, password },
    noRedirect: true,
  })
  const data = unwrap<LoginResponse>(res)
  if (!data || !data.token) {
    throw new ApiError('Login response did not contain a token', 200)
  }
  return data
}

export async function fetchMe(): Promise<UserResponse> {
  const res = await request<unknown>('/api/auth/me', { noRedirect: true })
  const data = unwrap<UserResponse>(res)
  return { ...data, roles: Array.isArray(data?.roles) ? data.roles : ['Administrator', 'All'] }
}

/* ------------------------------------------------------------------ */
/* DocTypes                                                            */
/* ------------------------------------------------------------------ */

export async function listDocTypes(): Promise<DocType[]> {
  const res = await request<unknown>('/api/doctype')
  const data = unwrap<DocType[]>(res)
  return Array.isArray(data) ? data : []
}

export async function getDocType(name: string): Promise<DocType> {
  const res = await request<unknown>(`/api/doctype/${encodeURIComponent(name)}`)
  return normalizeDocType(unwrap<DocType>(res))
}

export function normalizeDocType(dt: DocType): DocType {
  return {
    ...dt,
    fields: Array.isArray(dt.fields) ? dt.fields : [],
    permissions: Array.isArray(dt.permissions) ? dt.permissions : [],
  }
}

export async function saveDocType(dt: DocType): Promise<void> {
  await request('/api/doctype', { method: 'POST', body: dt })
}

export async function deleteDocType(name: string): Promise<void> {
  await request(`/api/doctype/${encodeURIComponent(name)}`, { method: 'DELETE' })
}

/* ------------------------------------------------------------------ */
/* Documents                                                           */
/* ------------------------------------------------------------------ */

export interface ListResult<T> {
  data: T[]
}

export async function listDocs(
  doctype: string,
  opts: { limit_start?: number; limit_page_length?: number; order_by?: string; filters?: unknown } = {},
): Promise<Doc[]> {
  const query: RequestOptions['query'] = {
    limit_start: opts.limit_start ?? 0,
    limit_page_length: opts.limit_page_length ?? 20,
    order_by: opts.order_by ?? 'modified desc',
  }
  if (opts.filters !== undefined) {
    query.filters = typeof opts.filters === 'string' ? opts.filters : JSON.stringify(opts.filters)
  }
  const res = await request<unknown>(`/api/resource/${encodeURIComponent(doctype)}`, { query })
  const unwrapped = unwrap<unknown>(res)
  if (Array.isArray(unwrapped)) return unwrapped as Doc[]
  if (unwrapped && typeof unwrapped === 'object' && Array.isArray((unwrapped as ListResult<Doc>).data)) {
    return (unwrapped as ListResult<Doc>).data
  }
  return []
}

export async function getDoc(doctype: string, name: string): Promise<Doc> {
  const res = await request<unknown>(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}`,
  )
  return unwrap<Doc>(res)
}

export async function createDoc(doctype: string, body: Doc): Promise<Doc> {
  const res = await request<unknown>(`/api/resource/${encodeURIComponent(doctype)}`, {
    method: 'POST',
    body,
  })
  return unwrap<Doc>(res)
}

export async function updateDoc(doctype: string, name: string, body: Doc): Promise<Doc> {
  const res = await request<unknown>(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}`,
    { method: 'PUT', body },
  )
  return unwrap<Doc>(res)
}

export async function deleteDoc(doctype: string, name: string): Promise<void> {
  await request(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}`,
    { method: 'DELETE' },
  )
}

export async function submitDoc(doctype: string, name: string): Promise<Doc> {
  const res = await request<unknown>(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}/submit`,
    { method: 'POST', body: {} },
  )
  return unwrap<Doc>(res)
}

export async function cancelDoc(doctype: string, name: string): Promise<Doc> {
  const res = await request<unknown>(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}/cancel`,
    { method: 'POST', body: {} },
  )
  return unwrap<Doc>(res)
}

export async function listVersions(doctype: string, name: string): Promise<Version[]> {
  const res = await request<unknown>(
    `/api/resource/${encodeURIComponent(doctype)}/${encodeURIComponent(name)}/versions`,
  )
  const data = unwrap<Version[]>(res)
  return Array.isArray(data) ? data : []
}

/* ------------------------------------------------------------------ */
/* Dev processes (full variant)                                        */
/* ------------------------------------------------------------------ */

export interface ProcessInfo {
  id: string
  command: string
  cwd: string
  pid?: number
  status: string
  exit_code?: number | null
  started_at?: string
  log_lines?: number
}

export async function listProcesses(): Promise<ProcessInfo[]> {
  const res = await request<unknown>('/api/dev/processes')
  const data = unwrap<ProcessInfo[]>(res)
  return Array.isArray(data) ? data : []
}

export async function startProcess(body: {
  command: string
  cwd?: string
  name?: string
}): Promise<ProcessInfo | null> {
  const res = await request<unknown>('/api/dev/processes', { method: 'POST', body })
  return unwrap<ProcessInfo | null>(res)
}

export async function stopProcess(id: string): Promise<void> {
  await request(`/api/dev/processes/${encodeURIComponent(id)}/stop`, { method: 'POST', body: {} })
}

export async function removeProcess(id: string): Promise<void> {
  await request(`/api/dev/processes/${encodeURIComponent(id)}`, { method: 'DELETE' })
}

export async function processLogs(id: string, lines = 200): Promise<string[]> {
  const res = await request<unknown>(`/api/dev/processes/${encodeURIComponent(id)}/logs`, {
    query: { lines },
  })
  const data = unwrap<{ lines?: string[] } | string[]>(res)
  if (Array.isArray(data)) return data
  return Array.isArray(data?.lines) ? data.lines : []
}
