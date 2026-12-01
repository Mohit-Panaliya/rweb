<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string
    subtitle?: string
    breadcrumbs?: { label: string; to?: string }[]
  }>(),
  {},
)
</script>

<template>
  <div class="border-b border-line bg-white">
    <div class="mx-auto w-full max-w-[1400px] px-6 pt-4">
      <nav v-if="breadcrumbs && breadcrumbs.length" class="mb-1.5 flex items-center gap-1 text-[12px] text-muted" aria-label="Breadcrumb">
        <template v-for="(b, i) in breadcrumbs" :key="i">
          <RouterLink v-if="b.to && i < breadcrumbs.length - 1" :to="b.to" class="hover:text-primary hover:underline">
            {{ b.label }}
          </RouterLink>
          <span v-else :class="i === breadcrumbs.length - 1 ? 'text-ink-soft' : ''">{{ b.label }}</span>
          <span v-if="i < breadcrumbs.length - 1" class="text-faint">
            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <path d="m9 6 6 6-6 6" />
            </svg>
          </span>
        </template>
      </nav>

      <div class="flex flex-wrap items-start justify-between gap-3 pb-3">
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-2">
            <h1 class="truncate text-[17px] font-semibold leading-7 tracking-tight text-ink">{{ title }}</h1>
            <slot name="badges" />
          </div>
          <p v-if="subtitle" class="mt-0.5 text-[12.5px] text-muted">{{ subtitle }}</p>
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
