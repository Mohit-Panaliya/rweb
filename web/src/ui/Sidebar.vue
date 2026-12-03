<script setup lang="ts">
import { computed, provide } from 'vue'
import { sidebarKey } from './sidebar'

const props = withDefaults(
  defineProps<{
    collapsed?: boolean
    width?: string
    collapsedWidth?: string
  }>(),
  { collapsed: false, width: '15rem', collapsedWidth: '3rem' },
)

const emit = defineEmits<{ (e: 'update:collapsed', v: boolean): void }>()

const collapsed = computed(() => props.collapsed)
provide(sidebarKey, {
  collapsed,
  toggle: () => emit('update:collapsed', !collapsed.value),
})
</script>

<template>
  <aside
    class="flex h-full flex-col overflow-hidden border-r border-outline-gray-1 bg-surface-base transition-[width] duration-150"
    :style="{ width: collapsed ? collapsedWidth : width }"
  >
    <slot />
  </aside>
</template>
