<script setup lang="ts">
defineProps<{ message?: string }>()
</script>

<template>
  <p v-if="message || $slots.default" class="flex items-start gap-1.5 text-sm text-ink-red-7" role="alert">
    <span class="lucide-triangle-alert mt-0.5 size-3.5 shrink-0" />
    <span><slot>{{ message }}</slot></span>
  </p>
</template>
