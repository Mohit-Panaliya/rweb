import { toast as uiToast } from 'frappe-ui'

/**
 * Desk toasts now go through frappe-ui's toast (vue-sonner), so they match
 * Frappe's own apps. The success/error/info/warning surface is kept unchanged
 * for every existing call site.
 */
export const toast = {
  success: (message: string) => uiToast.success(message),
  error: (message: string) => uiToast.error(message),
  info: (message: string) => uiToast.info(message),
  warning: (message: string) => uiToast.warning(message),
}
