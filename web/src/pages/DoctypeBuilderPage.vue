<script setup lang="ts">
import DocTypeBuilder from '../components/DocTypeBuilder.vue'

defineProps<{
  name?: string
  isNew?: boolean
}>()
</script>

<template>
  <DocTypeBuilder :name="name" :is-new="!!isNew" />
</template>
