/**
 * Shared control styling. Kept in one place so every input matches the
 * Frappe "Control" look: 28px tall, 6px radius, #d1d8dd border, blue focus ring.
 */

export const INPUT_CLASS =
  'h-7 w-full rounded-md border border-field-border bg-white px-2 text-[13px] text-ink placeholder:text-faint outline-none transition-[border-color,box-shadow] hover:border-[#b9c0c7] focus:border-primary focus:ring-2 focus:ring-primary/15 disabled:bg-[#f7f8f9] disabled:text-muted disabled:cursor-not-allowed read-only:bg-[#fafbfc]'

export const TEXTAREA_CLASS =
  'w-full min-h-[68px] resize-y rounded-md border border-field-border bg-white px-2 py-1.5 text-[13px] leading-relaxed text-ink placeholder:text-faint outline-none transition-[border-color,box-shadow] hover:border-[#b9c0c7] focus:border-primary focus:ring-2 focus:ring-primary/15 disabled:bg-[#f7f8f9] disabled:text-muted read-only:bg-[#fafbfc]'

export const MONO_INPUT_CLASS =
  'h-7 w-full rounded-md border border-field-border bg-white px-2 font-mono text-[12px] text-ink placeholder:text-faint outline-none transition-[border-color,box-shadow] hover:border-[#b9c0c7] focus:border-primary focus:ring-2 focus:ring-primary/15 disabled:bg-[#f7f8f9] disabled:text-muted'

export const CARD_CLASS = 'rounded-lg border border-line bg-white shadow-[0_1px_2px_rgba(16,24,40,0.04)]'

export const LABEL_CLASS = 'block text-[12px] font-medium text-ink-soft'
