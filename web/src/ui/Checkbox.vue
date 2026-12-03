<script setup lang="ts">
import { computed } from 'vue'
import { CheckboxIndicator, CheckboxRoot } from 'reka-ui'

const props = defineProps<{
  modelValue?: boolean | number | string | null
  label?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', v: boolean): void
}>()

const checked = computed(
  () => props.modelValue === 1 || props.modelValue === true || props.modelValue === '1',
)

function toggle() {
  if (props.disabled) return
  emit('update:modelValue', !checked.value)
}
</script>

<template>
  <label
    class="inline-flex select-none items-center gap-1.5"
    :class="disabled ? 'cursor-not-allowed opacity-60' : 'cursor-pointer'"
    @click.prevent="toggle"
  >
    <CheckboxRoot
      :model-value="checked"
      :disabled="disabled"
      class="flex size-3.5 shrink-0 items-center justify-center rounded-[3px] border border-outline-gray-3 bg-surface-base transition-colors data-[state=checked]:border-surface-gray-9 data-[state=checked]:bg-surface-gray-9 focus-visible:outline-none"
    >
      <CheckboxIndicator class="flex items-center justify-center text-white">
        <span class="lucide-check size-3" />
      </CheckboxIndicator>
    </CheckboxRoot>
    <span v-if="label || $slots.default" class="text-sm text-ink-gray-8">
      <slot>{{ label }}</slot>
    </span>
  </label>
</template>
