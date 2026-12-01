<script setup lang="ts">
import { computed } from 'vue'
import { INPUT_CLASS } from './styles'

const props = withDefaults(
  defineProps<{
    modelValue: string | number | null | undefined
    options: { value: string | number; label?: string }[]
    placeholder?: string
    disabled?: boolean
    emptyLabel?: string
  }>(),
  {},
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>()

const value = computed(() => (props.modelValue === null || props.modelValue === undefined ? '' : String(props.modelValue)))

function onChange(ev: Event) {
  emit('update:modelValue', (ev.target as HTMLSelectElement).value)
}
</script>

<template>
  <div class="relative">
    <select
      :class="[INPUT_CLASS, 'cursor-pointer appearance-none pr-7']"
      :value="value"
      :disabled="disabled"
      @change="onChange"
    >
      <option v-if="emptyLabel !== undefined" value="">{{ emptyLabel }}</option>
      <option v-else-if="!value && placeholder" value="" disabled>{{ placeholder }}</option>
      <option v-for="o in options" :key="String(o.value)" :value="String(o.value)">
        {{ o.label ?? o.value }}
      </option>
    </select>
    <svg
      class="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 text-faint"
      width="12"
      height="12"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="m6 9 6 6 6-6" />
    </svg>
  </div>
</template>
