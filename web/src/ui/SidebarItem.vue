<script setup lang="ts">
import { computed } from 'vue'
import type { RouteLocationRaw } from 'vue-router'
import { useSidebar } from './sidebar'

const props = defineProps<{
  label: string
  icon?: string
  route?: RouteLocationRaw
  active?: boolean
  suffix?: string
}>()

const { collapsed } = useSidebar()

const itemClass = computed(() => [
  'flex w-full items-center gap-2 rounded-5 py-1.5 text-sm transition-colors',
  collapsed.value ? 'justify-center px-0' : 'px-2',
  props.active ? 'bg-surface-gray-3 font-medium text-ink-gray-9' : 'text-ink-gray-7 hover:bg-surface-gray-2 hover:text-ink-gray-9',
])
</script>

<template>
  <RouterLink v-if="route" v-slot="{ href, navigate, isActive }" :to="route" custom>
    <a
      :href="href"
      :class="itemClass"
      :title="collapsed ? label : undefined"
      @click="navigate"
    >
      <span v-if="icon" :class="[icon, 'size-4 shrink-0 text-ink-gray-5']" />
      <span v-if="!collapsed" class="min-w-0 flex-1 truncate">{{ label }}</span>
      <span
        v-if="suffix && !collapsed"
        class="rounded-4 bg-surface-gray-2 px-1 py-0.5 text-[10px] font-medium text-ink-gray-5"
      >
        {{ suffix }}
      </span>
    </a>
  </RouterLink>
  <button
    v-else
    type="button"
    :class="itemClass"
    :title="collapsed ? label : undefined"
  >
    <span v-if="icon" :class="[icon, 'size-4 shrink-0 text-ink-gray-5']" />
    <span v-if="!collapsed" class="min-w-0 flex-1 truncate text-left">{{ label }}</span>
    <span
      v-if="suffix && !collapsed"
      class="rounded-4 bg-surface-gray-2 px-1 py-0.5 text-[10px] font-medium text-ink-gray-5"
    >
      {{ suffix }}
    </span>
  </button>
</template>
