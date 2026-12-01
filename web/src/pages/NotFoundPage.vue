<script setup lang="ts">
import { useRouter } from 'vue-router'
import AppButton from '../components/AppButton.vue'
import AppIcon from '../components/AppIcon.vue'

const router = useRouter()
</script>

<template>
  <div class="flex flex-col items-center justify-center px-6 py-24 text-center">
    <p class="font-mono text-[44px] font-bold leading-none text-line">404</p>
    <p class="mt-3 text-[14px] font-medium text-ink">Page not found</p>
    <p class="mt-1 max-w-sm text-[12.5px] text-muted">The page you are looking for doesn't exist or has moved.</p>
    <div class="mt-4 flex gap-2">
      <AppButton @click="router.back()">
        <template #icon><AppIcon name="chevron-left" :size="13" /></template>
        Go Back
      </AppButton>
      <AppButton variant="primary" @click="router.push('/doctypes')">
        <template #icon><AppIcon name="home" :size="13" /></template>
        DocTypes
      </AppButton>
    </div>
  </div>
</template>
