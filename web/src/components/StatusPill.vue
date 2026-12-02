<script setup lang="ts">
import { computed } from 'vue'
import { Badge } from 'frappe-ui'

const props = withDefaults(
  defineProps<{
    kind?: 'draft' | 'submitted' | 'cancelled' | 'neutral' | 'blue' | 'indigo' | 'warn'
    label?: string
    dot?: boolean
  }>(),
  { kind: 'neutral', dot: true },
)

const theme = computed<'gray' | 'blue' | 'green' | 'amber' | 'red' | 'violet'>(() => {
  switch (props.kind) {
    case 'submitted':
      return 'green'
    case 'cancelled':
      return 'red'
    case 'blue':
      return 'blue'
    case 'indigo':
      return 'violet'
    case 'warn':
      return 'amber'
    default:
      return 'gray'
  }
})

const dotClass = computed(() => {
  switch (props.kind) {
    case 'submitted':
      return 'bg-surface-green-7'
    case 'cancelled':
      return 'bg-surface-red-7'
    case 'blue':
      return 'bg-surface-blue-7'
    case 'indigo':
      return 'bg-surface-violet-7'
    case 'warn':
      return 'bg-surface-amber-7'
    default:
      return 'bg-surface-gray-6'
  }
})
</script>

<template>
  <Badge :theme="theme" variant="subtle" size="sm" :label="label">
    <template v-if="dot" #prefix>
      <span class="h-1.5 w-1.5 rounded-full" :class="dotClass" />
    </template>
    <slot />
  </Badge>
</template>
