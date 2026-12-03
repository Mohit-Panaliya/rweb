<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    label?: string
    theme?: 'gray' | 'red' | 'blue' | 'green'
    variant?: 'solid' | 'outline' | 'subtle' | 'ghost'
    size?: 'xs' | 'sm' | 'md' | 'lg'
    iconLeft?: string
    iconRight?: string
    loading?: boolean
    disabled?: boolean
    type?: 'button' | 'submit' | 'reset'
  }>(),
  { theme: 'gray', variant: 'solid', size: 'sm', type: 'button' },
)

const sizeClass = computed(
  () =>
    ({
      xs: 'h-6 gap-1 rounded-4 px-1.5 text-xs',
      sm: 'h-7 gap-1.5 rounded-4 px-2.5 text-sm',
      md: 'h-8 gap-1.5 rounded-5 px-3 text-sm',
      lg: 'h-9 gap-2 rounded-5 px-4 text-sm',
    })[props.size],
)

const iconSize = computed(() => (props.size === 'xs' ? 'size-3' : 'size-3.5'))

const palette = computed(
  () =>
    ({
      gray: {
        solid: 'bg-surface-gray-9 text-white hover:bg-surface-gray-10',
        outline: 'border border-outline-gray-2 bg-surface-base text-ink-gray-8 hover:bg-surface-gray-2',
        subtle: 'text-ink-gray-7 hover:bg-surface-gray-2',
        ghost: 'text-ink-gray-7 hover:bg-surface-gray-2',
      },
      red: {
        solid: 'bg-surface-red-6 text-white hover:bg-surface-red-7',
        outline: 'border border-outline-red-2 bg-surface-base text-ink-red-7 hover:bg-surface-red-1',
        subtle: 'text-ink-red-7 hover:bg-surface-red-1',
        ghost: 'text-ink-red-7 hover:bg-surface-red-1',
      },
      blue: {
        solid: 'bg-surface-blue-6 text-white hover:bg-surface-blue-7',
        outline: 'border border-outline-blue-2 bg-surface-base text-ink-blue-7 hover:bg-surface-blue-1',
        subtle: 'text-ink-blue-7 hover:bg-surface-blue-1',
        ghost: 'text-ink-blue-7 hover:bg-surface-blue-1',
      },
      green: {
        solid: 'bg-surface-green-6 text-white hover:bg-surface-green-7',
        outline: 'border border-outline-green-2 bg-surface-base text-ink-green-7 hover:bg-surface-green-1',
        subtle: 'text-ink-green-7 hover:bg-surface-green-1',
        ghost: 'text-ink-green-7 hover:bg-surface-green-1',
      },
    })[props.theme][props.variant],
)

const classes = computed(() => [
  'inline-flex shrink-0 select-none items-center justify-center whitespace-nowrap font-medium leading-none transition-colors focus-visible:outline-none disabled:pointer-events-none disabled:opacity-60',
  sizeClass.value,
  palette.value,
])
</script>

<template>
  <button :type="type" :disabled="disabled || loading" :class="classes">
    <span
      v-if="loading"
      class="animate-spin rounded-full border-2 border-current border-t-transparent"
      :class="iconSize"
    />
    <span v-else-if="iconLeft" :class="[iconLeft, iconSize]" />
    <span v-if="label || $slots.default" class="truncate"><slot>{{ label }}</slot></span>
    <span v-if="iconRight" :class="[iconRight, iconSize]" />
  </button>
</template>
