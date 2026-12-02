<script setup lang="ts">
import { computed } from 'vue'
import { Checkbox } from 'frappe-ui'

const props = defineProps<{
  modelValue: boolean | number | string | null | undefined
  label?: string
  disabled?: boolean
}>()
const emit = defineEmits<{ (e: 'update:modelValue', v: boolean): void }>()

const checked = computed(() => props.modelValue === 1 || props.modelValue === true || props.modelValue === '1')
</script>

<template>
  <Checkbox
    :model-value="checked"
    :label="label"
    :disabled="disabled"
    @update:model-value="(v: boolean | 0 | 1 | undefined) => emit('update:modelValue', v === true || v === 1)"
  />
</template>
