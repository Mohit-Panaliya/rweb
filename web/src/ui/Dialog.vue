<script setup lang="ts">
import { computed } from 'vue'
import {
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from 'reka-ui'

const props = withDefaults(
  defineProps<{
    open: boolean
    title?: string
    message?: string
    size?: 'sm' | 'md' | 'lg' | 'xl'
    hideClose?: boolean
  }>(),
  { size: 'md' },
)

const emit = defineEmits<{ (e: 'update:open', v: boolean): void }>()

const width = computed(
  () =>
    ({
      sm: 'max-w-md',
      md: 'max-w-lg',
      lg: 'max-w-2xl',
      xl: 'max-w-4xl',
    })[props.size],
)
</script>

<template>
  <DialogRoot :open="open" @update:open="(v: boolean) => emit('update:open', v)">
    <DialogPortal>
      <DialogOverlay
        class="fixed inset-0 z-40 bg-black/40 data-[state=open]:animate-in data-[state=closed]:animate-out"
      />
      <DialogContent
        class="fixed left-1/2 top-1/2 z-50 flex max-h-[85vh] w-[92vw] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-8 border border-outline-gray-1 bg-surface-base shadow-xl focus:outline-none"
        :class="width"
      >
        <div v-if="title || message" class="flex items-start justify-between gap-3 border-b border-outline-gray-1 px-5 py-3.5">
          <div class="min-w-0">
            <DialogTitle class="truncate text-base font-semibold text-ink-gray-9">
              {{ title }}
            </DialogTitle>
            <DialogDescription v-if="message" class="mt-0.5 truncate text-xs text-ink-gray-5">
              {{ message }}
            </DialogDescription>
          </div>
          <button
            v-if="!hideClose"
            type="button"
            class="flex size-6 shrink-0 items-center justify-center rounded-4 text-ink-gray-5 hover:bg-surface-gray-2 hover:text-ink-gray-8"
            aria-label="Close"
            @click="emit('update:open', false)"
          >
            <span class="lucide-x size-4" />
          </button>
        </div>
        <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
          <slot />
        </div>
        <div v-if="$slots.actions" class="flex shrink-0 items-center justify-end gap-2 border-t border-outline-gray-1 px-5 py-3">
          <slot name="actions" />
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
