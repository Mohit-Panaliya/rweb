<script setup lang="ts">
const props = defineProps<{
  modelValue: boolean | number | string | null | undefined
  label?: string
  disabled?: boolean
}>()
const emit = defineEmits<{ (e: 'update:modelValue', v: boolean): void }>()

function checked(): boolean {
  return props.modelValue === 1 || props.modelValue === true || props.modelValue === '1'
}
function onChange(ev: Event) {
  emit('update:modelValue', (ev.target as HTMLInputElement).checked)
}
</script>

<template>
  <label class="inline-flex items-center gap-2 select-none" :class="disabled ? 'opacity-60' : 'cursor-pointer'">
    <span class="relative inline-flex h-4 w-4 items-center justify-center">
      <input
        type="checkbox"
        class="peer h-4 w-4 cursor-pointer appearance-none rounded-[4px] border border-field-border bg-white transition-colors checked:border-primary checked:bg-primary disabled:cursor-not-allowed"
        :checked="checked()"
        :disabled="disabled"
        @change="onChange"
      />
      <svg
        class="pointer-events-none absolute h-3 w-3 text-white opacity-0 peer-checked:opacity-100"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="3.5"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="m4 12 5 5L20 6" />
      </svg>
    </span>
    <span v-if="label" class="text-[12.5px] text-ink-soft">{{ label }}</span>
  </label>
</template>
