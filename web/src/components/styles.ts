/**
 * Shared control styling, expressed in frappe-ui's Espresso tokens so every
 * raw input in the Desk (field editors, child tables, builder) matches the
 * official Frappe controls.
 */

export const INPUT_CLASS =
  'h-7 w-full rounded border border-outline-gray-2 bg-surface-white px-2 text-sm text-ink-gray-9 placeholder:text-ink-gray-3 outline-none transition-[border-color,box-shadow] hover:border-outline-gray-3 focus:border-outline-gray-4 focus:ring-2 focus:ring-outline-gray-3 disabled:bg-surface-gray-2 disabled:text-ink-gray-4 read-only:bg-surface-gray-1'

export const TEXTAREA_CLASS =
  'w-full min-h-[68px] resize-y rounded border border-outline-gray-2 bg-surface-white px-2 py-1.5 text-sm leading-relaxed text-ink-gray-9 placeholder:text-ink-gray-3 outline-none transition-[border-color,box-shadow] hover:border-outline-gray-3 focus:border-outline-gray-4 focus:ring-2 focus:ring-outline-gray-3 disabled:bg-surface-gray-2 disabled:text-ink-gray-4 read-only:bg-surface-gray-1'

export const MONO_INPUT_CLASS =
  'h-7 w-full rounded border border-outline-gray-2 bg-surface-white px-2 font-mono text-xs text-ink-gray-9 placeholder:text-ink-gray-3 outline-none transition-[border-color,box-shadow] hover:border-outline-gray-3 focus:border-outline-gray-4 focus:ring-2 focus:ring-outline-gray-3 disabled:bg-surface-gray-2 disabled:text-ink-gray-4'

export const CARD_CLASS = 'rounded-lg border border-outline-gray-1 bg-surface-white shadow-sm'

export const LABEL_CLASS = 'block text-xs font-medium text-ink-gray-5'
