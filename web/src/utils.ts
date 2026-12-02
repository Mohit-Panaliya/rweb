import type { DocField } from './api'

/** Layout fieldtypes which carry no stored value. */
const LAYOUT_TYPES = new Set([
  'Section Break',
  'Column Break',
  'Tab Break',
  'HTML',
  'Heading',
  'Button',
  'Fold',
])

export function isLayoutField(f: Pick<DocField, 'fieldtype'>): boolean {
  return LAYOUT_TYPES.has(f.fieldtype)
}

export function isTableField(f: Pick<DocField, 'fieldtype'>): boolean {
  return f.fieldtype === 'Table' || f.fieldtype === 'Table MultiSelect'
}

export const FIELD_TYPE_GROUPS: { group: string; types: string[] }[] = [
  {
    group: 'Layout',
    types: ['Section Break', 'Column Break', 'Tab Break', 'HTML', 'Heading'],
  },
  {
    group: 'Text',
    types: ['Data', 'Text', 'Small Text', 'Long Text', 'Text Editor', 'Markdown Editor', 'HTML Editor', 'Code', 'JSON'],
  },
  {
    group: 'Number',
    types: ['Int', 'Float', 'Currency', 'Percent', 'Rating', 'Duration', 'Check'],
  },
  {
    group: 'Date',
    types: ['Date', 'Datetime', 'Time'],
  },
  {
    group: 'Select',
    types: ['Select'],
  },
  {
    group: 'Link',
    types: ['Link', 'Dynamic Link'],
  },
  {
    group: 'Attach',
    types: ['Attach', 'Attach Image', 'Image', 'Barcode', 'Password', 'Color', 'Phone', 'Geolocation'],
  },
  {
    group: 'Table',
    types: ['Table', 'Table MultiSelect'],
  },
  {
    group: 'Other',
    types: ['Data'],
  },
]

export const ALL_FIELD_TYPES = Array.from(
  new Set(FIELD_TYPE_GROUPS.flatMap((g) => g.types)),
)

export const ROLES = [
  'Administrator',
  'All',
  'System Manager',
  'Sales User',
  'Purchase User',
  'Accounts User',
]

const SNAKE = /^[a-z][a-z0-9_]*$/

export function isSnakeCase(s: string): boolean {
  return SNAKE.test(s)
}

export function titleCaseFromFieldname(fieldname: string): string {
  return fieldname
    .split('_')
    .filter(Boolean)
    .map((w) => /\d/.test(w) ? w.toUpperCase() : w.charAt(0).toUpperCase() + w.slice(1))
    .join(' ')
}

/* ------------------------------------------------------------------ */
/* Dates                                                               */
/* ------------------------------------------------------------------ */

const pad = (n: number) => String(n).padStart(2, '0')

/**
 * Display a timestamp as `YYYY-MM-DD HH:mm` in local time.
 * Accepts ISO strings, `YYYY-MM-DD HH:mm:ss` (server/UTC), or epoch numbers.
 * Returns '' for empty input rather than crashing.
 */
export function formatDateTime(value: unknown): string {
  if (value === null || value === undefined || value === '') return ''
  if (value instanceof Date) {
    if (Number.isNaN(value.getTime())) return ''
    return `${value.getFullYear()}-${pad(value.getMonth() + 1)}-${pad(value.getDate())} ${pad(value.getHours())}:${pad(value.getMinutes())}`
  }
  if (typeof value === 'number') {
    const d = new Date(value)
    return Number.isNaN(d.getTime()) ? '' : formatDateTime(d)
  }
  const s = String(value).trim()
  if (!s) return ''
  // `2025-01-02 10:30:00` (no timezone) is interpreted as UTC by the backend.
  let iso = s
  if (/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}/.test(s) && !/[zZ]|[+-]\d{2}:?\d{2}$/.test(s)) {
    iso = s.replace(' ', 'T') + 'Z'
  }
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return ''
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

export function formatDate(value: unknown): string {
  const s = formatDateTime(value)
  return s ? s.slice(0, 10) : ''
}

const DATETIME_INPUT_RE = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2})?$/

/** Convert a stored datetime to an `<input type="datetime-local">` value. */
export function toDatetimeLocal(value: unknown): string {
  const s = formatDateTime(value)
  if (!s) return ''
  const [date, time] = s.split(' ')
  return `${date}T${time}`
}

/** Convert `<input type="datetime-local">` value back to `YYYY-MM-DD HH:mm:ss` (server shape). */
export function fromDatetimeLocal(value: string | null | undefined): string | null {
  if (!value) return null
  const v = String(value)
  if (!DATETIME_INPUT_RE.test(v)) return null
  const normalized = v.length === 16 ? `${v}:00` : v
  return normalized.replace('T', ' ')
}

/** Convert a stored date to `<input type="date">`. */
export function toDateInput(value: unknown): string {
  if (!value) return ''
  const s = String(value)
  if (/^\d{4}-\d{2}-\d{2}$/.test(s)) return s
  return formatDate(s)
}

/** Ensure a time value fits `<input type="time">` (`HH:mm:ss` or `HH:mm`). */
export function normalizeTimeInput(value: unknown): string {
  if (!value) return ''
  const s = String(value)
  const m = s.match(/^(\d{2}):(\d{2})(?::(\d{2}))?$/)
  return m ? (m[3] ? `${m[1]}:${m[2]}:${m[3]}` : `${m[1]}:${m[2]}`) : ''
}

/* ------------------------------------------------------------------ */
/* Numbers                                                             */
/* ------------------------------------------------------------------ */

/** Number input → null when empty/invalid; never coerces empty to 0. */
export function parseNumberInput(value: unknown, integer = false): number | null {
  if (value === null || value === undefined) return null
  const s = String(value).trim()
  if (s === '') return null
  const n = Number(s)
  if (!Number.isFinite(n)) return null
  return integer ? Math.trunc(n) : n
}

export const NUMERIC_FIELD_TYPES = new Set([
  'Int',
  'Float',
  'Currency',
  'Percent',
  'Rating',
  'Duration',
])

/**
 * Display a numeric field value. Int/Rating truncate; Currency/Percent default
 * to 2 decimals; Float/Duration without a declared precision drop binary noise
 * (0.1 + 0.2 → 0.3) while keeping the stored decimals.
 */
export function formatNumber(
  value: unknown,
  fieldtype: string,
  precision?: string | number,
): string {
  if (value === null || value === undefined || value === '') return ''
  const n = typeof value === 'number' ? value : Number(String(value).trim())
  if (!Number.isFinite(n)) return toText(value)
  if (fieldtype === 'Int' || fieldtype === 'Rating') return String(Math.trunc(n))
  let p = Number(precision)
  if (!Number.isInteger(p) || p < 0) {
    p = fieldtype === 'Currency' || fieldtype === 'Percent' ? 2 : -1
  }
  if (p >= 0) return n.toFixed(Math.min(p, 9))
  return String(Number.parseFloat(n.toPrecision(12)))
}

export function toText(v: unknown): string {
  if (v === null || v === undefined) return ''
  if (typeof v === 'string') return v
  if (typeof v === 'number' || typeof v === 'boolean') return String(v)
  try {
    return JSON.stringify(v)
  } catch {
    return ''
  }
}

/* ------------------------------------------------------------------ */
/* depends_on / mandatory_depends_on                                   */
/* ------------------------------------------------------------------ */

/** Evaluate a Frappe depends_on expression against the current doc values. */
export function evalDepends(expr: string | undefined, values: Record<string, unknown>): boolean {
  if (!expr || !expr.trim()) return true
  let e = expr.trim()
  if (e.startsWith('eval:')) e = e.slice(5).trim()

  const truthy = (v: unknown): boolean => {
    if (Array.isArray(v)) return v.length > 0
    if (typeof v === 'string') return v !== '' && v !== '0' && v !== 'false'
    return !!v
  }

  // Expressions that are not a simple doc.field reference: evaluate simple equality.
  const eqMatch = e.match(/^doc\.([A-Za-z0-9_]+)\s*(===|==|!==|!=)\s*(.+)$/)
  if (eqMatch) {
    const actual = values[eqMatch[1]]
    let expected: unknown = eqMatch[3].trim()
    if (/^(['"]).*\1$/.test(String(expected))) expected = String(expected).slice(1, -1)
    else if (expected === 'true') expected = true
    else if (expected === 'false') expected = false
    else if (!Number.isNaN(Number(expected)) && String(expected).trim() !== '') expected = Number(expected)
    const equal = actual === expected || String(actual) === String(expected)
    return eqMatch[2].startsWith('!') ? !equal : equal
  }

  const simple = e.match(/^doc\.([A-Za-z0-9_]+)$/)
  if (simple) return truthy(values[simple[1]])

  return true
}

/* ------------------------------------------------------------------ */
/* Misc                                                                */
/* ------------------------------------------------------------------ */

export function docstatusLabel(docstatus: number | undefined): string {
  if (docstatus === 1) return 'Submitted'
  if (docstatus === 2) return 'Cancelled'
  return 'Draft'
}

export function docstatusClass(docstatus: number | undefined): string {
  if (docstatus === 1) return 'bg-surface-green-1 text-ink-green-7'
  if (docstatus === 2) return 'bg-surface-red-1 text-ink-red-7'
  return 'bg-surface-gray-2 text-ink-gray-5'
}

export function pluralize(count: number, word: string): string {
  return `${count} ${word}${count === 1 ? '' : 's'}`
}

export function deepClone<T>(v: T): T {
  if (v === undefined || v === null) return v
  return JSON.parse(JSON.stringify(v)) as T
}
