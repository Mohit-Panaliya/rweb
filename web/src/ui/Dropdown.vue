<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuPortal,
  DropdownMenuRoot,
  DropdownMenuTrigger,
} from 'reka-ui'

type Option = {
  label: string
  icon?: string
  onClick?: () => void
  danger?: boolean
  disabled?: boolean
}

const props = withDefaults(
  defineProps<{
    options: Option[]
    matchTriggerWidth?: boolean
    align?: 'start' | 'center' | 'end'
  }>(),
  { align: 'end' },
)

const open = ref(false)
const contentStyle = computed(() =>
  props.matchTriggerWidth ? { minWidth: 'var(--reka-dropdown-menu-trigger-width)' } : undefined,
)
</script>

<template>
  <DropdownMenuRoot v-model:open="open">
    <DropdownMenuTrigger as-child>
      <slot :open="open">
        <button
          type="button"
          class="flex size-7 items-center justify-center rounded-4 text-ink-gray-6 hover:bg-surface-gray-2"
          aria-label="Menu"
        >
          <span class="lucide-chevron-down size-4" />
        </button>
      </slot>
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        :align="align"
        :side-offset="4"
        :style="contentStyle"
        class="z-50 min-w-[10rem] rounded-6 border border-outline-gray-1 bg-surface-base p-1 shadow-lg"
      >
        <DropdownMenuItem
          v-for="(option, index) in options"
          :key="index"
          :disabled="option.disabled"
          class="flex cursor-pointer select-none items-center gap-2 rounded-4 px-2 py-1.5 text-sm text-ink-gray-8 outline-none data-[disabled]:pointer-events-none data-[disabled]:opacity-50 data-[highlighted]:bg-surface-gray-2"
          :class="option.danger ? 'text-ink-red-7' : ''"
          @select="option.onClick && option.onClick()"
        >
          <span v-if="option.icon" :class="[option.icon, 'size-3.5 shrink-0 text-ink-gray-5']" :style="option.danger ? 'color: inherit' : ''" />
          <span class="truncate">{{ option.label }}</span>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>
