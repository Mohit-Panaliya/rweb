<script setup lang="ts">
/**
 * Maps /doctypes/<seg1>[/<seg2>] to the correct page component.
 * Static segments ("new", "list") always win over DocType names.
 */
import { computed } from 'vue'
import DoctypeBuilderPage from './DoctypeBuilderPage.vue'
import DocFormPage from './DocFormPage.vue'
import DocListPage from './DocListPage.vue'
import NotFoundPage from './NotFoundPage.vue'

const props = defineProps<{ seg1: string; seg2?: string }>()

const which = computed<'builder-new' | 'builder' | 'list' | 'doc-new' | 'doc-form' | 'missing'>(() => {
  const a = props.seg1
  const b = props.seg2
  if (!b) {
    if (a === 'new') return 'builder-new'
    return 'builder'
  }
  if (b === 'list') return 'list'
  if (b === 'new') return 'doc-new'
  return 'doc-form'
})
</script>

<template>
  <DoctypeBuilderPage v-if="which === 'builder-new'" :is-new="true" />
  <DoctypeBuilderPage v-else-if="which === 'builder'" :name="seg1" />
  <DocListPage v-else-if="which === 'list'" :doctype="seg1" />
  <DocFormPage v-else-if="which === 'doc-new'" :doctype="seg1" :is-new="true" />
  <DocFormPage v-else-if="which === 'doc-form'" :doctype="seg1" :name="seg2" />
  <NotFoundPage v-else />
</template>
