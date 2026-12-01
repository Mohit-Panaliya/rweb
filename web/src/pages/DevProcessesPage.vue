<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import PageHeader from '../components/PageHeader.vue'
import AppButton from '../components/AppButton.vue'
import AppIcon from '../components/AppIcon.vue'
import StatusPill from '../components/StatusPill.vue'
import {
  ApiError,
  listProcesses,
  processLogs,
  removeProcess,
  startProcess,
  stopProcess,
  type ProcessInfo,
} from '../api'
import { toast } from '../toast'
import { formatDateTime } from '../utils'

const rows = ref<ProcessInfo[]>([])
const loading = ref(true)
const unavailable = ref<string | null>(null)
const busy = ref<Record<string, boolean>>({})
const selected = ref<string | null>(null)
const logLines = ref<string[]>([])
const loadingLogs = ref(false)

const form = ref({ name: '', command: '', cwd: '' })
const starting = ref(false)

let timer: number | undefined

async function load(quiet = false) {
  if (!quiet) loading.value = true
  try {
    rows.value = await listProcesses()
    unavailable.value = null
  } catch (e) {
    if (e instanceof ApiError && (e.status === 404 || e.status === 403)) {
      unavailable.value = e.message
      rows.value = []
    } else if (!quiet) {
      toast.error(e instanceof ApiError ? e.message : 'Failed to load processes')
    }
  } finally {
    loading.value = false
  }
  if (selected.value) await loadLogs(selected.value, true)
}

async function start() {
  if (!form.value.command.trim()) {
    toast.error('Command is required')
    return
  }
  starting.value = true
  try {
    const proc = await startProcess({
      command: form.value.command.trim(),
      cwd: form.value.cwd.trim() || undefined,
      name: form.value.name.trim() || undefined,
    })
    toast.success(`Started ${proc?.id ?? 'process'}`)
    form.value = { name: '', command: '', cwd: '' }
    await load(true)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to start process')
  } finally {
    starting.value = false
  }
}

async function stop(id: string) {
  busy.value[id] = true
  try {
    await stopProcess(id)
    toast.info(`Stopped ${id}`)
    await load(true)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to stop process')
  } finally {
    busy.value[id] = false
  }
}

async function remove(id: string) {
  busy.value[id] = true
  try {
    await removeProcess(id)
    if (selected.value === id) {
      selected.value = null
      logLines.value = []
    }
    await load(true)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to remove process')
  } finally {
    busy.value[id] = false
  }
}

async function loadLogs(id: string, quiet = false) {
  if (!quiet) loadingLogs.value = true
  try {
    logLines.value = await processLogs(id, 200)
  } catch {
    if (!quiet) logLines.value = []
  } finally {
    loadingLogs.value = false
  }
}

async function toggleLogs(id: string) {
  if (selected.value === id) {
    selected.value = null
    return
  }
  selected.value = id
  await loadLogs(id)
}

function kind(status: string): 'submitted' | 'warn' | 'neutral' {
  if (status === 'running') return 'submitted'
  if (status === 'exited') return 'warn'
  return 'neutral'
}

onMounted(async () => {
  await load()
  timer = window.setInterval(() => load(true), 3000)
})

onBeforeUnmount(() => window.clearInterval(timer))
</script>

<template>
  <div>
    <PageHeader
      title="Dev processes"
      subtitle="Start and stop long-running services from the Desk. Requires Administrator."
    >
      <template #actions>
        <AppButton size="sm" @click="load()">
          <template #icon><AppIcon name="refresh" :size="13" /></template>
          Refresh
        </AppButton>
      </template>
    </PageHeader>

    <div class="mx-auto w-full max-w-[1400px] space-y-4 px-6 py-5">
      <div v-if="unavailable" class="rounded-lg border border-line bg-white px-6 py-10 text-center">
        <div class="mx-auto mb-3 flex h-10 w-10 items-center justify-center rounded-full bg-danger-bg text-danger">
          <AppIcon name="alert" :size="20" />
        </div>
        <p class="text-[13px] font-medium text-ink">Process control is not available</p>
        <p class="mt-1 text-[12px] text-muted">{{ unavailable }}</p>
        <p class="mt-2 text-[11.5px] text-faint">This needs the full build and an Administrator / System Manager session.</p>
      </div>

      <template v-else>
        <!-- Start form -->
        <form
          class="flex flex-col gap-3 rounded-lg border border-line bg-white p-4 shadow-[0_1px_2px_rgba(16,24,40,0.04)] md:flex-row md:items-end"
          @submit.prevent="start"
        >
          <label class="block md:w-40">
            <span class="mb-1 block text-[11px] font-medium uppercase tracking-[0.3px] text-muted">Name</span>
            <input
              v-model="form.name"
              placeholder="proc name"
              class="h-8 w-full rounded-md border border-field-border bg-white px-2 text-[12.5px] text-ink placeholder:text-faint outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            />
          </label>
          <label class="block flex-1">
            <span class="mb-1 block text-[11px] font-medium uppercase tracking-[0.3px] text-muted">Command</span>
            <input
              v-model="form.command"
              placeholder="npm run dev"
              class="h-8 w-full rounded-md border border-field-border bg-white px-2 font-mono text-[12.5px] text-ink placeholder:text-faint outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            />
          </label>
          <label class="block flex-1">
            <span class="mb-1 block text-[11px] font-medium uppercase tracking-[0.3px] text-muted">Working dir</span>
            <input
              v-model="form.cwd"
              placeholder="(server workdir)"
              class="h-8 w-full rounded-md border border-field-border bg-white px-2 font-mono text-[12.5px] text-ink placeholder:text-faint outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            />
          </label>
          <AppButton type="submit" variant="primary" :disabled="starting">
            <template #icon><AppIcon name="plus" :size="14" /></template>
            Start
          </AppButton>
        </form>

        <!-- List -->
        <div class="overflow-hidden rounded-lg border border-line bg-white shadow-[0_1px_2px_rgba(16,24,40,0.04)]">
          <div v-if="loading" class="px-4 py-10 text-center text-[12.5px] text-muted">Loading processes…</div>
          <div v-else-if="rows.length === 0" class="flex flex-col items-center gap-2 px-6 py-12 text-center">
            <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-primary-light text-primary">
              <AppIcon name="server" :size="20" />
            </div>
            <p class="text-[13px] font-medium text-ink">No processes</p>
            <p class="max-w-sm text-[12px] text-muted">Start a dev server, worker or build watcher above. Logs stream here.</p>
          </div>
          <table v-else class="w-full border-collapse text-[12.5px]">
            <thead>
              <tr class="border-b border-line bg-[#fafbfc] text-left text-[11px] font-semibold uppercase tracking-[0.3px] text-muted">
                <th class="px-4 py-2 font-semibold">Name</th>
                <th class="px-4 py-2 font-semibold">Command</th>
                <th class="px-4 py-2 font-semibold">Status</th>
                <th class="px-4 py-2 font-semibold">PID</th>
                <th class="px-4 py-2 font-semibold">Started</th>
                <th class="px-4 py-2 text-right font-semibold">Actions</th>
              </tr>
            </thead>
            <tbody>
              <template v-for="p in rows" :key="p.id">
                <tr class="border-b border-line-soft last:border-0 hover:bg-[#f8fafc]">
                  <td class="px-4 py-2.5 font-medium text-ink">{{ p.id }}</td>
                  <td class="px-4 py-2.5 font-mono text-[11.5px] text-ink-soft">{{ p.command }}</td>
                  <td class="px-4 py-2.5">
                    <StatusPill :kind="kind(p.status)" :label="p.status" />
                  </td>
                  <td class="px-4 py-2.5 tabular-nums text-ink-soft">{{ p.pid ?? '—' }}</td>
                  <td class="px-4 py-2.5 text-muted">{{ formatDateTime(p.started_at) || '—' }}</td>
                  <td class="px-4 py-2.5">
                    <div class="flex justify-end gap-1">
                      <AppButton size="sm" :disabled="busy[p.id]" @click="toggleLogs(p.id)">
                        <template #icon><AppIcon name="list" :size="13" /></template>
                        Logs
                      </AppButton>
                      <AppButton
                        v-if="p.status === 'running'"
                        size="sm"
                        :disabled="busy[p.id]"
                        @click="stop(p.id)"
                      >
                        <template #icon><AppIcon name="x" :size="13" /></template>
                        Stop
                      </AppButton>
                      <AppButton
                        v-else
                        size="sm"
                        variant="danger"
                        :disabled="busy[p.id]"
                        @click="remove(p.id)"
                      >
                        <template #icon><AppIcon name="trash" :size="13" /></template>
                        Remove
                      </AppButton>
                    </div>
                  </td>
                </tr>
                <tr v-if="selected === p.id" class="border-b border-line-soft bg-[#0b1020]">
                  <td colspan="6" class="p-0">
                    <div class="max-h-72 overflow-auto px-4 py-3">
                      <div class="mb-2 flex items-center justify-between">
                        <span class="font-mono text-[11px] text-white/50">{{ p.id }} · last 200 lines</span>
                        <button class="text-[11px] text-white/60 hover:text-white" @click="toggleLogs(p.id)">close</button>
                      </div>
                      <p v-if="loadingLogs" class="text-[11.5px] text-white/50">Loading…</p>
                      <pre v-else-if="logLines.length === 0" class="font-mono text-[11.5px] leading-5 text-white/50">(no output yet)</pre>
                      <pre v-else class="whitespace-pre-wrap break-all font-mono text-[11.5px] leading-5 text-white/85">{{ logLines.join('\n') }}</pre>
                    </div>
                  </td>
                </tr>
              </template>
            </tbody>
          </table>
        </div>
      </template>
    </div>
  </div>
</template>
