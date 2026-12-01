<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    kind?: 'draft' | 'submitted' | 'cancelled' | 'neutral' | 'blue' | 'indigo' | 'warn'
    label?: string
    dot?: boolean
  }>(),
  { kind: 'neutral', dot: true },
)

const cls = computed(() => {
  switch (props.kind) {
    case 'submitted':
      return 'bg-ok-bg text-ok'
    case 'cancelled':
      return 'bg-danger-bg text-danger'
    case 'blue':
      return 'bg-primary-light text-primary'
    case 'indigo':
      return 'bg-indigo-bg text-indigo'
    case 'warn':
      return 'bg-warn-bg text-warn'
    case 'draft':
    case 'neutral':
    default:
      return 'bg-line-soft text-muted'
  }
})
const dotCls = computed(() => {
  switch (props.kind) {
    case 'submitted':
      return 'bg-ok'
    case 'cancelled':
      return 'bg-danger'
    case 'blue':
      return 'bg-primary'
    case 'indigo':
      return 'bg-indigo'
    case 'warn':
      return 'bg-warn'
    default:
      return 'bg-faint'
  }
})

</script>

<template>
  <span
    :class="['inline-flex items-center gap-1 rounded px-1.5 py-[1px] text-[11px] font-medium leading-[18px] whitespace-nowrap', cls]"
  >
    <span v-if="dot" :class="['h-[5px] w-[5px] rounded-full', dotCls]" />
    <slot>{{ label }}</slot>
  </span>
</template>
