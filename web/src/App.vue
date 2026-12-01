<script setup lang="ts">
import { watch } from 'vue'
import { useRoute } from 'vue-router'
import { FrappeUIProvider } from 'frappe-ui'
import ToastHost from './components/ToastHost.vue'

const route = useRoute()
watch(
  () => route.fullPath,
  () => {
    const base = 'rweb · Desk'
    document.title = route.name === 'login' ? `Sign in · ${base}` : base
  },
  { immediate: true },
)
</script>

<template>
  <FrappeUIProvider>
    <RouterView />
    <ToastHost />
  </FrappeUIProvider>
</template>
