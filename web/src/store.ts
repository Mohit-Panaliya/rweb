import { reactive } from 'vue'
import { getDocType, type DocType } from './api'

interface StoreState {
  doctypes: Map<string, DocType>
  doctypeList: DocType[] | null
  listError: string | null
  inflight: Map<string, Promise<DocType>>
}

export const store = reactive<StoreState>({
  doctypes: new Map(),
  doctypeList: null,
  listError: null,
  inflight: new Map(),
})

/** Fetch doctype metadata (with child-table metadata) once, cached by name. */
export async function ensureLoaded(name: string): Promise<DocType> {
  if (!name) throw new Error('DocType name is required')
  const cached = store.doctypes.get(name)
  if (cached) return cached
  const pending = store.inflight.get(name)
  if (pending) return pending

  const p = getDocType(name)
    .then((dt) => {
      store.doctypes.set(name, dt)
      return dt
    })
    .finally(() => {
      store.inflight.delete(name)
    })
  store.inflight.set(name, p)
  return p
}

export function getCached(name: string): DocType | undefined {
  return store.doctypes.get(name)
}

export function putDocType(dt: DocType) {
  store.doctypes.set(dt.name, dt)
  if (store.doctypeList) {
    const idx = store.doctypeList.findIndex((d) => d.name === dt.name)
    if (idx >= 0) store.doctypeList.splice(idx, 1, dt)
    else store.doctypeList.push(dt)
  }
}

export function removeDocType(name: string) {
  store.doctypes.delete(name)
  if (store.doctypeList) {
    const idx = store.doctypeList.findIndex((d) => d.name === name)
    if (idx >= 0) store.doctypeList.splice(idx, 1)
  }
  store.inflight.delete(name)
}

export function clearStore() {
  store.doctypes.clear()
  store.inflight.clear()
  store.doctypeList = null
  store.listError = null
}

/** True for Frappe flags that arrive as 0/1, true/false, "0"/"1". */
export function flag(v: unknown): boolean {
  return v === 1 || v === true || v === '1'
}
