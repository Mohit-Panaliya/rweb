<script setup lang="ts">
/**
 * NOTE: this component deliberately renders a SINGLE root element so that
 * listeners passed by the parent (e.g. @click="save") are inherited. A
 * fragment root would silently drop them.
 */
defineOptions({ inheritAttrs: true })

withDefaults(
  defineProps<{
    variant?: 'default' | 'primary' | 'danger' | 'ghost' | 'subtle'
    size?: 'xs' | 'sm' | 'md'
    disabled?: boolean
    loading?: boolean
    type?: 'button' | 'submit'
    block?: boolean
  }>(),
  { variant: 'default', size: 'md', type: 'button' },
)
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    :class="[
      'inline-flex items-center justify-center gap-1.5 rounded-md font-medium whitespace-nowrap transition-colors duration-100 select-none',
      'disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30',
      size === 'xs' ? 'h-6 px-2 text-[11px]' : size === 'sm' ? 'h-7 px-2.5 text-xs' : 'h-8 px-3 text-[13px]',
      variant === 'primary'
        ? 'bg-primary text-white border border-primary hover:bg-primary-hover active:bg-primary-active shadow-[0_1px_1px_rgba(16,24,40,.06)]'
        : variant === 'danger'
          ? 'bg-white text-danger border border-danger-border hover:bg-danger-bg'
          : variant === 'ghost'
            ? 'text-ink-soft border border-transparent hover:bg-hover hover:text-ink'
            : variant === 'subtle'
              ? 'bg-white text-ink-soft border border-transparent hover:bg-hover'
              : 'bg-white text-ink-soft border border-field-border hover:bg-hover hover:text-ink',
      block ? 'w-full' : '',
    ]"
  >
    <svg
      v-if="loading"
      class="animate-spin"
      :width="size === 'md' ? 14 : 12"
      :height="size === 'md' ? 14 : 12"
      viewBox="0 0 24 24"
      fill="none"
    >
      <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="3" opacity="0.25" />
      <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
    </svg>
    <slot v-else name="icon" />
    <slot />
  </button>
</template>
