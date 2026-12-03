<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    label?: string
    theme?: 'gray' | 'green' | 'red' | 'blue' | 'violet' | 'amber'
    variant?: 'subtle' | 'solid' | 'outline'
    size?: 'sm' | 'md'
  }>(),
  { theme: 'gray', variant: 'subtle', size: 'sm' },
)

const palette = computed(
  () =>
    ({
      gray: {
        subtle: 'bg-surface-gray-2 text-ink-gray-7',
        solid: 'bg-surface-gray-9 text-white',
        outline: 'border border-outline-gray-2 text-ink-gray-7',
      },
      green: {
        subtle: 'bg-surface-green-1 text-ink-green-7',
        solid: 'bg-surface-green-6 text-white',
        outline: 'border border-outline-green-2 text-ink-green-7',
      },
      red: {
        subtle: 'bg-surface-red-1 text-ink-red-7',
        solid: 'bg-surface-red-6 text-white',
        outline: 'border border-outline-red-2 text-ink-red-7',
      },
      blue: {
        subtle: 'bg-surface-blue-1 text-ink-blue-7',
        solid: 'bg-surface-blue-6 text-white',
        outline: 'border border-outline-blue-2 text-ink-blue-7',
      },
      violet: {
        subtle: 'bg-surface-violet-1 text-ink-violet-7',
        solid: 'bg-surface-violet-6 text-white',
        outline: 'border border-outline-violet-2 text-ink-violet-7',
      },
      amber: {
        subtle: 'bg-surface-amber-1 text-ink-amber-7',
        solid: 'bg-surface-amber-6 text-white',
        outline: 'border border-outline-amber-2 text-ink-amber-7',
      },
    })[props.theme][props.variant],
)
</script>

<template>
  <span
    class="inline-flex items-center gap-1 whitespace-nowrap rounded-4 font-medium leading-none"
    :class="[palette, size === 'sm' ? 'px-1.5 py-0.5 text-xs' : 'px-2 py-1 text-sm']"
  >
    <slot name="prefix" />
    <span v-if="label || $slots.default"><slot>{{ label }}</slot></span>
  </span>
</template>
