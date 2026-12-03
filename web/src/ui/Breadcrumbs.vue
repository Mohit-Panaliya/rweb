<script setup lang="ts">
defineProps<{
  items: { label: string; route?: string }[]
}>()
</script>

<template>
  <nav aria-label="Breadcrumb">
    <ol class="flex flex-wrap items-center gap-1 text-xs text-ink-gray-5">
      <li v-for="(item, index) in items" :key="index" class="flex items-center gap-1">
        <span v-if="index > 0" class="lucide-chevron-right size-3 text-ink-gray-4" />
        <RouterLink
          v-if="item.route"
          :to="item.route"
          class="rounded-2 hover:text-ink-gray-8 hover:underline"
        >
          {{ item.label }}
        </RouterLink>
        <span v-else class="text-ink-gray-7" aria-current="page">{{ item.label }}</span>
      </li>
    </ol>
  </nav>
</template>
