<script setup lang="ts">
import { computed } from 'vue'
import { INPUT_CLASS, MONO_INPUT_CLASS } from './styles'

const props = withDefaults(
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

const cls = computed(() => (props.mono ? MONO_INPUT_CLASS : INPUT_CLASS))

function onInput(ev: Event) {
  emit('update:modelValue', (ev.target as HTMLInputElement).value)
}
</script>

<template>
  <input
    :class="cls"
    :type="type"
    :value="modelValue"
    :placeholder="placeholder"
    :disabled="disabled"
    :readonly="readonly"
    :autofocus="autofocus"
    :name="name"
    :autocomplete="autocomplete"
    :inputmode="inputmode"
    @input="onInput"
    @keydown.enter="emit('enter')"
  />
</template>
