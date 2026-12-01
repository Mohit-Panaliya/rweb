<script setup lang="ts">
import DocForm from '../components/DocForm.vue'

defineProps<{
  doctype: string
  name?: string
  isNew?: boolean
}>()
</script>

<template>
  <DocForm :doctype="doctype" :name="name" :is-new="!!isNew" />
</template>
