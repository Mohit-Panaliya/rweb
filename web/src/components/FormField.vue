<script setup lang="ts">
withDefaults(
  defineProps<{
    label?: string
    reqd?: boolean
    description?: string
    error?: string | null
    small?: boolean
    layout?: 'inline' | 'stack'
  }>(),
  { layout: 'stack' },
)
</script>

<template>
  <div :class="layout === 'inline' ? 'flex items-center gap-3' : 'flex flex-col gap-1'">
    <label v-if="label" :class="['text-[12px] font-medium text-ink-soft', layout === 'inline' ? 'w-32 shrink-0 text-right' : '']">
      {{ label }}
      <span v-if="reqd" class="text-danger">*</span>
    </label>
    <div :class="layout === 'inline' ? 'min-w-0 flex-1' : ''">
      <slot />
      <p v-if="error" class="mt-1 text-[11px] text-danger">{{ error }}</p>
      <p v-else-if="description" class="mt-1 text-[11px] text-faint">{{ description }}</p>
    </div>
  </div>
</template>
