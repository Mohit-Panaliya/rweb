<script setup lang="ts">
import { computed } from 'vue'
import { Select } from 'frappe-ui'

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

const uiOptions = computed(() => {
  const opts = props.options.map((o) => ({ label: o.label ?? String(o.value), value: o.value }))
  if (props.emptyLabel !== undefined) return [{ label: props.emptyLabel, value: '' }, ...opts]
  return opts
})

const model = computed(() => (value.value === '' && props.emptyLabel === undefined ? null : value.value))

function onUpdate(next: string | number | null | undefined) {
  emit('update:modelValue', next === null || next === undefined ? '' : String(next))
}
</script>

<template>
  <Select
    size="sm"
    variant="outline"
    :model-value="model"
    :options="uiOptions"
    :placeholder="placeholder"
    :disabled="disabled"
    @update:model-value="onUpdate"
  />
</template>
