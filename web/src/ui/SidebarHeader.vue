<script setup lang="ts">
import { useSidebar } from './sidebar'

defineProps<{ title?: string; subtitle?: string }>()
const { collapsed } = useSidebar()
</script>

<template>
  <div class="flex h-12 shrink-0 items-center gap-2 border-b border-outline-gray-1 px-2">
    <span v-if="$slots.prefix" class="flex size-7 shrink-0 items-center justify-center overflow-hidden rounded-4">
      <slot name="prefix" />
    </span>
    <div v-if="!collapsed" class="min-w-0 flex-1 leading-tight">
      <p class="truncate text-sm font-semibold text-ink-gray-9">{{ title }}</p>
      <p v-if="subtitle" class="truncate text-[10.5px] text-ink-gray-5">{{ subtitle }}</p>
    </div>
  </div>
</template>
