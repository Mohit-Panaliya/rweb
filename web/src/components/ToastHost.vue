<script setup lang="ts">
import { computed } from 'vue'
import { toasts, dismiss } from '../toast'

const styles: Record<string, string> = {
  success: 'border-ok/30 bg-white text-ink',
  error: 'border-danger/30 bg-white text-ink',
  warning: 'border-warn/30 bg-white text-ink',
  info: 'border-primary/30 bg-white text-ink',
}
const accents: Record<string, string> = {
  success: 'bg-ok',
  error: 'bg-danger',
  warning: 'bg-warn',
  info: 'bg-primary',
}
const glyphs: Record<string, string> = {
  success: '✓',
  error: '!',
  warning: '!',
  info: 'i',
}

const items = computed(() => toasts)
</script>

<template>
  <div class="fixed right-4 bottom-4 z-[100] flex w-[340px] max-w-[calc(100vw-2rem)] flex-col gap-2">
    <TransitionGroup
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="opacity-0 translate-y-1"
      leave-active-class="transition duration-100 ease-in"
      leave-to-class="opacity-0"
    >
      <div
        v-for="t in items"
        :key="t.id"
        :class="['relative flex items-start gap-2.5 overflow-hidden rounded-md border px-3 py-2.5 shadow-lg shadow-black/5', styles[t.kind]]"
        role="status"
      >
        <span
          v-if="t.kind !== 'success'"
          :class="['mt-0.5 flex h-[18px] w-[18px] shrink-0 items-center justify-center rounded-full text-[11px] font-bold text-white', accents[t.kind]]"
        >
          {{ glyphs[t.kind] }}
        </span>
        <span v-else class="mt-0.5 flex h-[18px] w-[18px] shrink-0 items-center justify-center rounded-full bg-[#0d8a3e] text-white">
          <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12.5 4.5 4.5L19 7" /></svg>
        </span>
        <p class="flex-1 text-[12.5px] leading-snug break-words">{{ t.message }}</p>
        <button
          class="mt-0.5 shrink-0 rounded p-0.5 text-faint hover:bg-hover hover:text-ink"
          aria-label="Dismiss"
          @click="dismiss(t.id)"
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>
