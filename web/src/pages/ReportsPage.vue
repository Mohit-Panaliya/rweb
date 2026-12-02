<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Button } from 'frappe-ui'
import { ApiError, listDocs, runReport, type Doc, type ReportRun } from '../api'
import { paths } from '../router'

const router = useRouter()
const reports = ref<Doc[]>([])
const loading = ref(true)
const running = ref(false)
const selected = ref('')
const run = ref<ReportRun | null>(null)
const error = ref('')

const current = computed(() => reports.value.find((r) => r.name === selected.value))
const columns = computed(() => run.value?.columns ?? [])

async function loadReports() {
  loading.value = true
  error.value = ''
  try {
    reports.value = await listDocs('Report', {
      limit_page_length: 100,
      order_by: 'modified desc',
      filters: [['disabled', '=', 0]],
    })
    if (reports.value.length && !selected.value) {
      const first = reports.value[0]?.name
      if (first) await runSelected(first)
    }
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Could not load reports'
  } finally {
    loading.value = false
  }
}

async function runSelected(name: string) {
  selected.value = name
  running.value = true
  error.value = ''
  try {
    run.value = await runReport(name)
  } catch (e) {
    run.value = null
    error.value = e instanceof ApiError ? e.message : 'Report failed'
  } finally {
    running.value = false
  }
}

onMounted(loadReports)
</script>

<template>
  <div class="flex h-[calc(100vh-3rem)] flex-col">
    <header class="flex h-12 shrink-0 items-center gap-2 border-b border-outline-gray-1 bg-surface-white px-4">
      <span class="lucide-table-2 size-4 text-ink-gray-5" />
      <h1 class="text-base font-medium text-ink-gray-9">Reports</h1>
      <span v-if="run" class="text-sm text-ink-gray-4">{{ run.result.length }} rows</span>
      <div class="ml-auto flex items-center gap-2">
        <Button theme="gray" variant="subtle" size="sm" icon-left="lucide-play" label="Run" :loading="running" @click="runSelected(selected)" />
        <Button theme="gray" variant="solid" size="sm" icon-left="lucide-plus" label="New Report" @click="router.push(paths.docNew('Report'))" />
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <aside class="w-56 shrink-0 overflow-y-auto border-r border-outline-gray-1 bg-surface-gray-1 py-2">
        <p class="px-3 pb-1 text-xs text-ink-gray-5">Query Reports</p>
        <p v-if="loading" class="px-3 py-2 text-sm text-ink-gray-4">Loading…</p>
        <p v-else-if="!reports.length" class="px-3 py-2 text-sm text-ink-gray-4">
          No reports yet. Create one to get started.
        </p>
        <button
          v-for="report in reports"
          :key="report.name"
          class="block w-full px-3 py-1.5 text-left text-sm transition-colors"
          :class="report.name === selected ? 'bg-surface-white font-medium text-ink-gray-9' : 'text-ink-gray-7 hover:bg-surface-gray-2 hover:text-ink-gray-9'"
          @click="report.name && runSelected(report.name)"
        >
          {{ report.name }}
        </button>
      </aside>

      <section class="min-w-0 flex-1 overflow-auto bg-surface-gray-1 p-4">
        <p v-if="error" class="mb-3 rounded-6 border border-outline-red-2 bg-surface-red-1 px-3 py-2 text-sm text-ink-red-7">{{ error }}</p>
        <p v-if="current && current.ref_doctype" class="mb-2 text-xs text-ink-gray-4">Source: {{ current.ref_doctype }}</p>

        <div v-if="run" class="overflow-auto rounded-8 border border-outline-gray-1 bg-surface-white">
          <table class="min-w-full border-collapse text-sm">
            <thead class="sticky top-0 bg-surface-gray-1">
              <tr>
                <th
                  v-for="column in columns"
                  :key="column.fieldname"
                  class="border-b border-outline-gray-1 px-3 py-1.5 text-left font-medium text-ink-gray-5"
                >
                  {{ column.label }}
                </th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(row, idx) in run.result" :key="idx" class="even:bg-surface-gray-1">
                <td
                  v-for="column in columns"
                  :key="column.fieldname"
                  class="border-b border-outline-gray-1 px-3 py-1.5 text-ink-gray-9"
                >
                  {{ row[column.fieldname] ?? '' }}
                </td>
              </tr>
              <tr v-if="!run.result.length">
                <td :colspan="Math.max(columns.length, 1)" class="px-3 py-6 text-center text-ink-gray-4">No rows</td>
              </tr>
            </tbody>
          </table>
        </div>
        <p v-else-if="!loading && !error && reports.length" class="text-sm text-ink-gray-4">Select a report.</p>
      </section>
    </div>
  </div>
</template>
