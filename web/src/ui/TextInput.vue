<script setup lang="ts">
import { computed } from 'vue'

defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    modelValue?: string | number | null
    type?: string
    placeholder?: string
    disabled?: boolean
    readonly?: boolean
    autofocus?: boolean
    name?: string
    autocomplete?: string
    inputmode?: 'text' | 'numeric' | 'decimal' | 'email' | 'tel' | 'url' | 'search'
    label?: string
    description?: string
    size?: 'sm' | 'md'
    variant?: 'outline' | 'subtle'
  }>(),
  { type: 'text', size: 'sm', variant: 'outline' },
)

const emit = defineEmits<{
  (e: 'update:modelValue', v: string): void
  (e: 'enter'): void
}>()

const box = computed(() => [
  'w-full border text-ink-gray-8 placeholder-ink-gray-4 transition-colors focus:outline-none',
  props.size === 'md' ? 'h-8 rounded-5 px-2.5 text-sm' : 'h-7 rounded-4 px-2 text-sm',
  props.variant === 'subtle'
    ? 'border-transparent bg-surface-gray-2 hover:bg-surface-gray-3 focus:border-outline-gray-4 focus:bg-surface-base'
    : 'border-outline-gray-2 bg-surface-base hover:border-outline-gray-3 focus:border-outline-gray-4',
  props.disabled ? 'cursor-not-allowed opacity-60' : '',
])

function onInput(event: Event) {
  emit('update:modelValue', (event.target as HTMLInputElement).value)
}
</script>

<template>
  <div class="w-full">
    <label v-if="label" class="mb-1 block text-xs font-medium text-ink-gray-5">{{ label }}</label>
    <div class="relative">
      <span
        v-if="$slots.prefix"
        class="pointer-events-none absolute inset-y-0 left-2 flex items-center text-ink-gray-5"
      >
        <slot name="prefix" />
      </span>
      <input
        v-bind="$attrs"
        :value="modelValue ?? ''"
        :type="type"
        :placeholder="placeholder"
        :disabled="disabled"
        :readonly="readonly"
        :autofocus="autofocus"
        :name="name"
        :autocomplete="autocomplete"
        :inputmode="inputmode"
        :class="[box, $slots.prefix ? 'pl-7' : '', $slots.suffix ? 'pr-7' : '']"
        @input="onInput"
        @keydown.enter="emit('enter')"
      />
      <span
        v-if="$slots.suffix"
        class="pointer-events-none absolute inset-y-0 right-2 flex items-center text-ink-gray-5"
      >
        <slot name="suffix" />
      </span>
    </div>
    <p v-if="description" class="mt-1 text-xs text-ink-gray-5">{{ description }}</p>
  </div>
</template>
