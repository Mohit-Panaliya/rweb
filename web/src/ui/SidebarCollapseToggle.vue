<script setup lang="ts">
import { useSidebar } from './sidebar'

const { collapsed, toggle } = useSidebar()
</script>

<template>
  <button
    type="button"
    class="flex h-7 w-full items-center gap-2 rounded-4 px-2 text-xs text-ink-gray-5 transition-colors hover:bg-surface-gray-2 hover:text-ink-gray-8"
    :class="collapsed ? 'justify-center px-0' : ''"
    :title="collapsed ? 'Expand sidebar' : 'Collapse sidebar'"
    @click="toggle"
  >
    <span :class="[collapsed ? 'lucide-chevron-right' : 'lucide-chevron-left', 'size-3.5']" />
    <span v-if="!collapsed" class="truncate">{{ collapsed ? 'Expand' : 'Collapse' }}</span>
  </button>
</template>
