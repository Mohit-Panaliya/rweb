import { toast as sonner } from 'vue-sonner'

/**
 * Desk toasts. Reka UI has no toast primitive, so we use vue-sonner (the same
 * renderer frappe-ui used) and keep the success/error/info/warning surface
 * unchanged for every call site.
 */
export const toast = {
  success: (message: string) => sonner.success(message),
  error: (message: string) => sonner.error(message),
  info: (message: string) => sonner.info(message),
  warning: (message: string) => sonner.warning(message),
}
