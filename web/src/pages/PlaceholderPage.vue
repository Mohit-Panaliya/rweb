<script setup lang="ts">
import { useRouter } from 'vue-router'
import AppButton from '../components/AppButton.vue'
import AppIcon from '../components/AppIcon.vue'
import PageHeader from '../components/PageHeader.vue'

defineProps<{ title: string; subtitle?: string }>()
const router = useRouter()
</script>

<template>
  <div>
    <PageHeader :title="title" :subtitle="subtitle" />
    <div class="mx-auto w-full max-w-[1400px] px-6 py-5">
      <div class="flex flex-col items-center gap-3 rounded-lg border border-dashed border-line bg-white px-6 py-16 text-center">
        <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-line-soft text-muted">
          <AppIcon name="server" :size="22" />
        </div>
        <p class="text-[13.5px] font-medium text-ink">{{ title }} is coming soon</p>
        <p class="max-w-sm text-[12.5px] text-muted">This area of rweb Desk is not built yet. Check back later.</p>
        <AppButton size="sm" class="mt-1" @click="router.push('/doctypes')">Go to DocTypes</AppButton>
      </div>
    </div>
  </div>
</template>
