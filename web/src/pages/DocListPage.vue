<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { paths } from '../router'
import AppButton from '../components/AppButton.vue'
import AppIcon from '../components/AppIcon.vue'
import PageHeader from '../components/PageHeader.vue'
import StatusPill from '../components/StatusPill.vue'
import { ApiError, listDocs, type Doc, type DocField, type DocType } from '../api'
import { ensureLoaded, flag } from '../store'
import { docstatusLabel, formatDateTime, formatNumber, isLayoutField, isTableField, NUMERIC_FIELD_TYPES, toText } from '../utils'
import { toast } from '../toast'

const props = defineProps<{ doctype: string }>()

const route = useRoute()
const router = useRouter()

const PAGE_SIZE = 20
const loading = ref(true)
const error = ref<string | null>(null)
const docType = ref<DocType | null>(null)
const rows = ref<Doc[]>([])
const query = ref('')
const page = ref(0)
const selected = ref<Record<string, boolean>>({})

const doctypeParam = computed(() => props.doctype)

const titleField = computed(() => {
  const tf = docType.value?.title_field
  if (tf && docType.value?.fields?.some((f) => f.fieldname === tf)) return tf
  return 'name'
})

const headerLabel = computed(() => titleField.value === 'name' ? 'ID' : (labelFor(titleField.value) || titleField.value))

function labelFor(fieldname: string): string {
  const f = docType.value?.fields?.find((x) => x.fieldname === fieldname)
  return f?.label || ''
}

const listColumns = computed<DocField[]>(() => {
  const fields = (docType.value?.fields ?? []).filter(
    (f) => !isLayoutField(f) && !isTableField(f) && flag(f.in_list_view) && !flag(f.hidden) && f.fieldname !== 'name',
  )
  return fields.slice(0, 4)
})

const displayColumns = computed(() => {
  const cols: { fieldname: string; label: string }[] = [{ fieldname: 'name', label: 'ID' }]
  for (const f of listColumns.value) {
    if (f.fieldname === 'name') {
      cols[0] = { fieldname: 'name', label: f.label || 'Name' }
      continue
    }
    cols.push({ fieldname: f.fieldname, label: f.label || f.fieldname })
  }
  return cols
})

void headerLabel

const hasDocstatusColumn = computed(() => displayColumns.value.some((c) => c.fieldname === 'docstatus'))

const startIndex = computed(() => page.value * PAGE_SIZE)
const rangeStart = computed(() => (rows.value.length ? startIndex.value + 1 : 0))
const rangeEnd = computed(() => startIndex.value + rows.value.length)
const hasNext = computed(() => rows.value.length === PAGE_SIZE)

const selectedNames = computed(() => Object.keys(selected.value).filter((k) => selected.value[k]))
const allSelectedOnPage = computed(() => rows.value.length > 0 && rows.value.every((r) => r.name && selected.value[r.name]))

function filtersFor(q: string): unknown {
  if (!q) return undefined
  return [[titleField.value, 'like', `%${q}%`]]
}

async function load() {
  const name = doctypeParam.value
  if (!name) return
  loading.value = true
  error.value = null
  try {
    if (!docType.value || docType.value.name !== name) {
      docType.value = await ensureLoaded(name)
    }
    const data = await listDocs(name, {
      limit_start: page.value * PAGE_SIZE,
      limit_page_length: PAGE_SIZE,
      order_by: 'modified desc',
      filters: filtersFor(query.value.trim()),
    })
    rows.value = data
    selected.value = {}
  } catch (e) {
    const msg = e instanceof ApiError ? e.message : 'Failed to load records'
    error.value = msg
    toast.error(msg)
    rows.value = []
  } finally {
    loading.value = false
  }
}

watch(doctypeParam, () => {
  docType.value = null
  page.value = 0
  query.value = ''
  load()
})

let searchTimer: number | undefined
watch(query, () => {
  window.clearTimeout(searchTimer)
  searchTimer = window.setTimeout(() => {
    page.value = 0
    load()
  }, 300)
})

function openRow(d: Doc) {
  router.push(paths.docForm(doctypeParam.value, String(d.name)))
}

function newDoc() {
  router.push(paths.docNew(doctypeParam.value))
}

function prevPage() {
  if (page.value === 0) return
  page.value--
  load()
}
function nextPage() {
  if (!hasNext.value) return
  page.value++
  load()
}

function toggleAll(ev: Event) {
  const on = (ev.target as HTMLInputElement).checked
  const next: Record<string, boolean> = {}
  if (on) for (const r of rows.value) if (r.name) next[r.name] = true
  selected.value = next
}

function toggleOne(name: string | undefined, ev: Event) {
  if (!name) return
  selected.value = { ...selected.value, [name]: (ev.target as HTMLInputElement).checked }
}

function cellText(row: Doc, fieldname: string): string {
  const v = row[fieldname]
  if (v === null || v === undefined || v === '') {
    // Fall back to the title field when showing the ID column.
    if (fieldname === 'name' && titleField.value !== 'name') return toText(row[titleField.value]) || '—'
    return '—'
  }
  if (typeof v === 'boolean') return v ? 'Yes' : 'No'
  if (Array.isArray(v)) return `[${v.length} rows]`
  if (typeof v === 'object') return toText(v)
  const field = docType.value?.fields?.find((x) => x.fieldname === fieldname)
  if (field && NUMERIC_FIELD_TYPES.has(field.fieldtype)) {
    const text = formatNumber(v, field.fieldtype, field.precision)
    if (text !== '') return text
  }
  return String(v)
}

function isCheckColumn(fieldname: string): boolean {
  const f = docType.value?.fields?.find((x) => x.fieldname === fieldname)
  return f?.fieldtype === 'Check'
}

onMounted(load)
</script>

<template>
  <div>
    <PageHeader
      :title="doctypeParam"
      :breadcrumbs="[{ label: 'DocTypes', to: '/doctypes' }, { label: doctypeParam, to: `/doctypes/${doctypeParam}` }, { label: 'List' }]"
      :subtitle="docType?.description || (docType ? `Records stored in ${docType.name}` : 'Loading…')"
    >
      <template #badges>
        <StatusPill v-if="docType && flag(docType.is_submittable)" kind="indigo" :dot="false" label="Submittable" />
        <StatusPill v-if="docType && flag(docType.istable)" kind="blue" :dot="false" label="Child Table" />
      </template>
      <template #actions>
        <div class="relative">
          <span class="pointer-events-none absolute left-2 top-1/2 -translate-y-1/2 text-faint">
            <AppIcon name="search" :size="13" />
          </span>
          <input
            v-model="query"
            :placeholder="`Search by ${titleField === 'name' ? 'name' : labelFor(titleField) || titleField}…`"
            class="h-8 w-56 rounded-md border border-field-border bg-white pl-7 pr-2 text-[13px] text-ink placeholder:text-faint outline-none transition focus:border-primary focus:ring-2 focus:ring-primary/15"
          />
        </div>
        <AppButton @click="router.push(paths.builder(doctypeParam))">
          <template #icon><AppIcon name="sliders" :size="14" /></template>
          DocType
        </AppButton>
        <AppButton variant="primary" @click="newDoc">
          <template #icon><AppIcon name="plus" :size="14" /></template>
          Add {{ doctypeParam }}
        </AppButton>
      </template>
    </PageHeader>

    <div class="mx-auto w-full max-w-[1400px] px-6 py-5">
      <div class="overflow-hidden rounded-lg border border-line bg-white shadow-[0_1px_2px_rgba(16,24,40,0.04)]">
        <!-- loading skeleton -->
        <div v-if="loading">
          <div v-for="i in 6" :key="i" class="flex items-center gap-4 border-b border-line-soft px-4 py-3 last:border-0">
            <div class="h-3 w-3 animate-pulse rounded bg-line-soft" />
            <div class="h-3 w-1/5 animate-pulse rounded bg-line-soft" />
            <div class="h-3 w-24 animate-pulse rounded bg-line-soft" />
            <div class="ml-auto h-3 w-28 animate-pulse rounded bg-line-soft" />
          </div>
        </div>

        <div v-else-if="error" class="flex flex-col items-center gap-3 px-6 py-14 text-center">
          <div class="flex h-10 w-10 items-center justify-center rounded-full bg-danger-bg text-danger">
            <AppIcon name="alert" :size="20" />
          </div>
          <p class="text-[13px] font-medium text-ink">Could not load records</p>
          <p class="max-w-md text-[12px] text-muted">{{ error }}</p>
          <AppButton size="sm" @click="load">Retry</AppButton>
        </div>

        <div v-else-if="rows.length === 0" class="flex flex-col items-center gap-3 px-6 py-16 text-center">
          <div class="flex h-12 w-12 items-center justify-center rounded-xl bg-primary-light text-primary">
            <AppIcon name="file" :size="24" />
          </div>
          <p class="text-[14px] font-medium text-ink">{{ query ? 'No matching records' : `No ${doctypeParam} records yet` }}</p>
          <p class="max-w-sm text-[12.5px] text-muted">
            {{ query ? `Nothing matches “${query}”. Try a different search term.` : 'Create your first record to see it listed here.' }}
          </p>
          <AppButton v-if="!query" variant="primary" class="mt-1" @click="newDoc">
            <template #icon><AppIcon name="plus" :size="14" /></template>
            Add {{ doctypeParam }}
          </AppButton>
        </div>

        <table v-else class="w-full border-collapse text-[12.5px]">
          <thead>
            <tr class="border-b border-line bg-[#fafbfc] text-left text-[11px] font-semibold uppercase tracking-[0.3px] text-muted">
              <th class="w-9 px-3 py-2">
                <input
                  type="checkbox"
                  class="h-[14px] w-[14px] cursor-pointer rounded border-field-border accent-primary"
                  :checked="allSelectedOnPage"
                  @change="toggleAll"
                />
              </th>
              <th v-for="c in displayColumns" :key="c.fieldname" class="px-3 py-2 font-semibold">{{ c.label }}</th>
              <th class="px-3 py-2 font-semibold">Modified</th>
              <th v-if="!hasDocstatusColumn" class="px-3 py-2 font-semibold">Docstatus</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="row in rows"
              :key="row.name || Math.random()"
              class="cursor-pointer border-b border-line-soft last:border-0 hover:bg-[#f8fafc]"
              @click="openRow(row)"
            >
              <td class="px-3 py-2.5" @click.stop>
                <input
                  type="checkbox"
                  class="h-[14px] w-[14px] cursor-pointer rounded border-field-border accent-primary"
                  :checked="!!(row.name && selected[row.name])"
                  @change="toggleOne(row.name, $event)"
                />
              </td>
              <td
                v-for="(c, ci) in displayColumns"
                :key="c.fieldname"
                :class="['px-3 py-2.5', ci === 0 ? 'font-medium text-ink' : 'text-ink-soft']"
              >
                <template v-if="isCheckColumn(c.fieldname) && row[c.fieldname] !== null">
                  <span v-if="row[c.fieldname] === 1 || row[c.fieldname] === true || row[c.fieldname] === '1'" class="text-ok">✓</span>
                  <span v-else class="text-faint">—</span>
                </template>
                <template v-else>{{ cellText(row, c.fieldname) }}</template>
              </td>
              <td class="px-3 py-2.5 tabular-nums text-muted">{{ formatDateTime(row.modified) || '—' }}</td>
              <td class="px-3 py-2.5">
                <StatusPill
                  :kind="row.docstatus === 1 ? 'submitted' : row.docstatus === 2 ? 'cancelled' : 'draft'"
                  :label="docstatusLabel(Number(row.docstatus ?? 0))"
                />
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="mt-3 flex flex-wrap items-center justify-between gap-2">
        <p class="text-[11.5px] text-muted">
          <template v-if="rows.length">Showing <span class="font-medium tabular-nums text-ink-soft">{{ rangeStart }}–{{ rangeEnd }}</span></template>
          <template v-else>No records</template>
          <span v-if="selectedNames.length" class="ml-2 rounded bg-primary-light px-1.5 py-0.5 text-[11px] font-medium text-primary">{{ selectedNames.length }} selected</span>
        </p>
        <div class="flex items-center gap-2">
          <AppButton size="sm" :disabled="page === 0 || loading" @click="prevPage">
            <template #icon><AppIcon name="chevron-left" :size="12" /></template>
            Previous
          </AppButton>
          <span class="rounded border border-line bg-white px-2 py-1 text-[11.5px] tabular-nums text-ink-soft">Page {{ page + 1 }}</span>
          <AppButton size="sm" :disabled="!hasNext || loading" @click="nextPage">
            Next
            <template #icon><AppIcon name="chevron-right" :size="12" /></template>
          </AppButton>
        </div>
      </div>
    </div>
  </div>
</template>
