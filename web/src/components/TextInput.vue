<script setup lang="ts">
import { TextInput as UiTextInput } from '../ui'

withDefaults(
  defineProps<{
    modelValue: string
    type?: string
    placeholder?: string
    disabled?: boolean
    readonly?: boolean
    mono?: boolean
    autofocus?: boolean
    name?: string
    autocomplete?: string
    inputmode?: 'text' | 'numeric' | 'decimal' | 'email' | 'tel' | 'url' | 'search'
  }>(),
  { type: 'text' },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void; (e: 'enter'): void }>()
</script>

<template>
  <UiTextInput
    size="sm"
    variant="outline"
    :model-value="modelValue"
    :type="type"
    :placeholder="placeholder"
    :disabled="disabled"
    :readonly="readonly"
    :autofocus="autofocus"
    :name="name"
    :autocomplete="autocomplete"
    :inputmode="inputmode"
    :class="mono ? 'font-mono' : ''"
    @update:model-value="(v: string) => emit('update:modelValue', v)"
    @keydown.enter="emit('enter')"
  />
</template>
