<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { paths } from '../router'
import AppButton from '../components/AppButton.vue'
import AppIcon from '../components/AppIcon.vue'
import PageHeader from '../components/PageHeader.vue'
import StatusPill from '../components/StatusPill.vue'
import { ApiError, listDocTypes, type DocType } from '../api'
import { store } from '../store'
import { formatDateTime } from '../utils'
import { toast } from '../toast'

const router = useRouter()
const loading = ref(true)
const error = ref<string | null>(null)
const query = ref('')
const rows = ref<DocType[]>([])

function isTrue(v: unknown) {
  return v === 1 || v === true || v === '1'
}

function countDataFields(dt: DocType): number {
  return (dt.fields ?? []).filter(
    (f) =>
      !['Section Break', 'Column Break', 'Tab Break', 'HTML', 'Heading', 'Button', 'Fold'].includes(f.fieldtype),
  ).length
}

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  const base = q
    ? rows.value.filter(
        (d) =>
          d.name.toLowerCase().includes(q) ||
          (d.module ?? '').toLowerCase().includes(q) ||
          (d.description ?? '').toLowerCase().includes(q),
      )
    : rows.value
  return [...base].sort((a, b) => a.name.localeCompare(b.name))
})

const tableCount = computed(() => filtered.value.filter((d) => isTrue(d.istable)).length)
const modifiedOf = (dt: DocType): string => {
  const v = (dt as Record<string, unknown>).modified
  return typeof v === 'string' ? v : ''
}

async function load() {
  loading.value = true
  error.value = null
  try {
    const list = await listDocTypes()
    rows.value = list
    store.doctypeList = list
    for (const d of list) store.doctypes.set(d.name, d)
  } catch (e) {
    const msg = e instanceof ApiError ? e.message : 'Failed to load DocTypes'
    error.value = msg
    toast.error(msg)
  } finally {
    loading.value = false
  }
}

function open(dt: DocType) {
  router.push(paths.builder(dt.name))
}

onMounted(load)
</script>

<template>
  <div>
    <PageHeader title="DocTypes" :subtitle="`${rows.length} DocType${rows.length === 1 ? '' : 's'} · ${tableCount} child table${tableCount === 1 ? '' : 's'}`">
      <template #actions>
        <div class="relative">
          <span class="pointer-events-none absolute left-2 top-1/2 -translate-y-1/2 text-faint">
            <AppIcon name="search" :size="13" />
          </span>
          <input
            v-model="query"
            placeholder="Search DocTypes…"
            class="h-8 w-56 rounded-md border border-field-border bg-white pl-7 pr-2 text-[13px] text-ink placeholder:text-faint outline-none transition focus:border-primary focus:ring-2 focus:ring-primary/15"
          />
        </div>
        <AppButton variant="primary" @click="router.push(paths.builder())">
          <template #icon><AppIcon name="plus" :size="14" /></template>
          New DocType
        </AppButton>
      </template>
    </PageHeader>

    <div class="mx-auto w-full max-w-[1400px] px-6 py-5">
      <div class="overflow-hidden rounded-lg border border-line bg-white shadow-[0_1px_2px_rgba(16,24,40,0.04)]">
        <!-- Loading -->
        <div v-if="loading" class="space-y-0">
          <div v-for="i in 6" :key="i" class="flex items-center gap-4 border-b border-line-soft px-4 py-3 last:border-0">
            <div class="h-3 w-1/4 animate-pulse rounded bg-line-soft" />
            <div class="h-3 w-16 animate-pulse rounded bg-line-soft" />
            <div class="ml-auto h-3 w-24 animate-pulse rounded bg-line-soft" />
          </div>
        </div>

        <!-- Error -->
        <div v-else-if="error" class="flex flex-col items-center gap-3 px-6 py-14 text-center">
          <div class="flex h-10 w-10 items-center justify-center rounded-full bg-danger-bg text-danger">
            <AppIcon name="alert" :size="20" />
          </div>
          <p class="text-[13px] font-medium text-ink">Could not load DocTypes</p>
          <p class="max-w-md text-[12px] text-muted">{{ error }}</p>
          <AppButton size="sm" @click="load">
            <template #icon><AppIcon name="refresh" :size="13" /></template>
            Retry
          </AppButton>
        </div>

        <!-- Empty (no doctypes at all) -->
        <div v-else-if="rows.length === 0" class="flex flex-col items-center gap-3 px-6 py-16 text-center">
          <div class="flex h-12 w-12 items-center justify-center rounded-xl bg-primary-light text-primary">
            <AppIcon name="layers" :size="24" />
          </div>
          <p class="text-[14px] font-medium text-ink">No DocTypes yet</p>
          <p class="max-w-sm text-[12.5px] text-muted">
            DocTypes define the shape of your documents. Create your first one to get started.
          </p>
          <AppButton variant="primary" class="mt-1" @click="router.push(paths.builder())">
            <template #icon><AppIcon name="plus" :size="14" /></template>
            New DocType
          </AppButton>
        </div>

        <!-- Empty (filtered) -->
        <div v-else-if="filtered.length === 0" class="px-6 py-14 text-center text-[12.5px] text-muted">
          No DocTypes match “{{ query }}”.
        </div>

        <!-- Table -->
        <table v-else class="w-full border-collapse text-[12.5px]">
          <thead>
            <tr class="border-b border-line bg-[#fafbfc] text-left text-[11px] font-semibold uppercase tracking-[0.3px] text-muted">
              <th class="px-4 py-2 font-semibold">Name</th>
              <th class="px-4 py-2 font-semibold">Module</th>
              <th class="px-4 py-2 font-semibold">Table</th>
              <th class="px-4 py-2 text-right font-semibold">Fields</th>
              <th class="px-4 py-2 font-semibold">Modified</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="dt in filtered"
              :key="dt.name"
              class="cursor-pointer border-b border-line-soft last:border-0 hover:bg-[#f8fafc]"
              @click="open(dt)"
            >
              <td class="px-4 py-2.5">
                <div class="flex items-center gap-2">
                  <AppIcon name="doc-text" :size="14" class="text-faint" />
                  <span class="font-medium text-ink">{{ dt.name }}</span>
                  <StatusPill v-if="isTrue(dt.is_submittable)" kind="indigo" :dot="false" label="Submittable" />
                  <StatusPill v-if="isTrue(dt.issingle)" kind="warn" :dot="false" label="Single" />
                </div>
              </td>
              <td class="px-4 py-2.5 text-ink-soft">{{ dt.module || '—' }}</td>
              <td class="px-4 py-2.5">
                <span v-if="isTrue(dt.istable)" class="inline-flex items-center gap-1 rounded bg-primary-light px-1.5 py-0.5 text-[11px] font-medium text-primary">
                  Child
                </span>
                <span v-else class="text-faint">—</span>
              </td>
              <td class="px-4 py-2.5 text-right tabular-nums text-ink-soft">{{ countDataFields(dt) }}</td>
              <td class="px-4 py-2.5 text-muted">{{ formatDateTime(modifiedOf(dt)) || '—' }}</td>
            </tr>
          </tbody>
        </table>
      </div>

      <p class="mt-3 text-[11.5px] text-faint">
        Tip: open a DocType to manage its fields, permissions and settings, then browse its records from the “Open Records” action.
      </p>
    </div>
  </div>
</template>
