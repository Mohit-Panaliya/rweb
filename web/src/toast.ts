import { reactive } from 'vue'

export type ToastKind = 'success' | 'error' | 'info' | 'warning'

export interface Toast {
  id: number
  kind: ToastKind
  message: string
}

let seq = 0
export const toasts = reactive<Toast[]>([])

function push(kind: ToastKind, message: string, ttl = 4200) {
  const id = ++seq
  toasts.push({ id, kind, message })
  if (ttl > 0) {
    window.setTimeout(() => dismiss(id), ttl)
  }
  return id
}

export function dismiss(id: number) {
  const idx = toasts.findIndex((t) => t.id === id)
  if (idx >= 0) toasts.splice(idx, 1)
}

export const toast = {
  success: (msg: string) => push('success', msg),
  error: (msg: string) => push('error', msg, 6500),
  info: (msg: string) => push('info', msg),
  warning: (msg: string) => push('warning', msg, 5500),
}
