<script setup lang="ts">
import { useSidebar } from './sidebar'

defineProps<{ label?: string }>()
const { collapsed } = useSidebar()
</script>

<template>
  <div class="space-y-0.5">
    <p v-if="label && !collapsed" class="px-2 pb-0.5 pt-1.5 text-[10px] font-semibold uppercase tracking-wide text-ink-gray-4">
      {{ label }}
    </p>
    <slot />
  </div>
</template>
