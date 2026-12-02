<script setup lang="ts">
import { computed } from 'vue'
import { Breadcrumbs } from 'frappe-ui'

const props = defineProps<{
  title: string
  subtitle?: string
  breadcrumbs?: { label: string; to?: string }[]
}>()

const items = computed(() =>
  (props.breadcrumbs ?? []).map((b) => (b.to ? { label: b.label, route: b.to } : { label: b.label })),
)
</script>

<template>
  <div class="border-b border-outline-gray-1 bg-surface-white">
    <div class="mx-auto w-full max-w-[1400px] px-6 pb-0 pt-4">
      <Breadcrumbs v-if="items.length" :items="items" class="mb-2" />

      <div class="flex flex-wrap items-start justify-between gap-3 pb-3">
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-2">
            <h1 class="truncate text-xl font-semibold leading-7 text-ink-gray-9">{{ title }}</h1>
            <slot name="badges" />
          </div>
          <p v-if="subtitle" class="mt-0.5 text-sm text-ink-gray-5">{{ subtitle }}</p>
          <slot name="meta" />
        </div>
        <div class="flex shrink-0 flex-wrap items-center gap-2">
          <slot name="actions" />
        </div>
      </div>

      <slot name="tabs" />
    </div>
  </div>
</template>
