<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { paths } from '../router'
import AppButton from './AppButton.vue'
import AppIcon from './AppIcon.vue'
import ChildTable, { type ChildRow } from './ChildTable.vue'
import DocFieldInput from './DocFieldInput.vue'
import PageHeader from './PageHeader.vue'
import StatusPill from './StatusPill.vue'
import { ApiError, cancelDoc, createDoc, deleteDoc, getDoc, listVersions, submitDoc, updateDoc, type Doc, type DocField, type DocType, type Version } from '../api'
import { planLayout, type FieldColumn } from '../layout'
import { ensureLoaded, getCached, flag } from '../store'
import { deepClone, docstatusLabel, evalDepends, formatDateTime, isLayoutField, isTableField, toText } from '../utils'
import { toast } from '../toast'

const props = defineProps<{
  doctype: string
  name?: string
  isNew?: boolean
}>()

const router = useRouter()

const loading = ref(true)
const saving = ref(false)
const busy = ref<'submit' | 'cancel' | 'delete' | null>(null)
const loadError = ref<string | null>(null)
const docType = ref<DocType | null>(null)
const doc = ref<Doc>({})
const isExisting = ref(false)
const tab = ref<'details' | 'versions'>('details')
const versions = ref<Version[]>([])
const versionsLoading = ref(false)
const versionsLoaded = ref(false)
const fieldErrors = reactive<Record<string, string>>({})
const collapsedSections = reactive<Record<string, boolean>>({})

/* ---------------- metadata ---------------- */

const submittable = computed(() => flag(docType.value?.is_submittable))
const docstatus = computed<number>(() => Number(doc.value.docstatus ?? 0))
const isReadOnlyDoc = computed(() => docstatus.value === 1)

const dataFields = computed(() => (docType.value?.fields ?? []).filter((f) => !isLayoutField(f)))

const titleValue = computed(() => {
  const tf = docType.value?.title_field
  if (tf && doc.value[tf] !== undefined && doc.value[tf] !== null && doc.value[tf] !== '') return toText(doc.value[tf])
  return ''
})

const displayName = computed(() => {
  if (isExisting.value && props.name) return props.name
  if (props.name) return String(props.name)
  return `New ${props.doctype}`
})

/* ---------------- layout ---------------- */

interface RenderedColumn {
  key: string
  fields: DocField[]
  span: number
}
interface RenderedSection {
  key: string
  label: string
  collapsible: boolean
  columns: RenderedColumn[]
}
interface RenderedTab {
  key: string
  label: string
  sections: RenderedSection[]
}

function visible(f: DocField): boolean {
  if (flag(f.hidden)) return false
  if (isLayoutField(f)) return true
  const dep = String(f.depends_on || '').trim()
  if (dep) {
    // A field whose depends_on is false is hidden.
    if (!evalDepends(dep, doc.value as Record<string, unknown>)) return false
  }
  return true
}

function columnSpan(col: FieldColumn): number {
  // A child table spans the full width; so does a column holding one.
  if (col.fields.some((f) => isTableField(f))) return 12
  if (col.fields.length === 0) return 12
  const w = col.width
  if (w === 1) return 12
  if (w === 3) return 4
  return 6
}

const layout = computed<RenderedTab[]>(() => {
  const dtFields = docType.value?.fields ?? []
  // Filter hidden fields upfront so sections without visible fields collapse away.
  const kept = dtFields.filter((f) => isLayoutField(f) || visible(f))
  const tabs = planLayout(kept)

  return tabs.map((t) => ({
    key: t.key,
    label: t.label,
    sections: t.sections
      .map((s) => {
        const cols: RenderedColumn[] = s.columns
          .map((c, i) => {
            const flds = c.fields.filter((f) => visible(f) || isLayoutField(f))
            return { key: `${s.key}-c${i}`, fields: flds, span: flds.length === 0 ? 0 : columnSpan(c) }
          })
          .filter((c) => c.fields.length > 0)
        return { key: s.key, label: s.label, collapsible: s.collapsible, columns: cols }
      })
      .filter((s) => s.columns.length > 0),
  }))
})

const hasTabs = computed(() => (layout.value.length > 1) || (layout.value.length === 1 && !!layout.value[0].label))
const activeLayoutTab = computed(() => layout.value[0] ?? { key: 'x', label: '', sections: [] })
const activeDocTab = ref(0)
watch(layout, () => {
  if (activeDocTab.value >= layout.value.length) activeDocTab.value = 0
})

/* ---------------- field state helpers ---------------- */

function isReqd(f: DocField): boolean {
  if (flag(f.reqd)) return true
  const m = String(f.mandatory_depends_on || '').trim()
  if (m) return evalDepends(m, doc.value as Record<string, unknown>)
  return false
}

function isReadOnly(f: DocField): boolean {
  if (flag(f.read_only)) return true
  if (isReadOnlyDoc.value) return !flag(f.allow_on_submit)
  return false
}

function isTable(f: DocField): boolean {
  return isTableField(f)
}

function tableRows(f: DocField): ChildRow[] {
  const v = doc.value[f.fieldname]
  return Array.isArray(v) ? (v as ChildRow[]) : []
}

function setTableRows(f: DocField, rows: ChildRow[]) {
  doc.value = { ...doc.value, [f.fieldname]: rows }
}

function childMeta(name: string | undefined) {
  if (!name) return undefined
  return getCached(name)
}

function setValue(f: DocField, v: unknown) {
  doc.value = { ...doc.value, [f.fieldname]: v }
  if (fieldErrors[f.fieldname]) delete fieldErrors[f.fieldname]
}

function fieldValue(f: DocField): unknown {
  const v = doc.value[f.fieldname]
  return v === undefined ? (f.fieldtype === 'Check' ? 0 : null) : v
}

/* ---------------- loading ---------------- */

function seedDefaults(dt: DocType): Doc {
  const seed: Doc = { doctype: dt.name, docstatus: 0 }
  for (const f of dt.fields ?? []) {
    if (isLayoutField(f)) continue
    if (isTableField(f)) {
      seed[f.fieldname] = []
      continue
    }
    if (f.default !== undefined && f.default !== null && f.default !== '') {
      seed[f.fieldname] = f.default
    }
  }
  return seed
}

async function load() {
  loading.value = true
  loadError.value = null
  try {
    const dt = await ensureLoaded(props.doctype)
    docType.value = dt

    if (props.isNew || !props.name) {
      isExisting.value = false
      doc.value = seedDefaults(dt)
      // Warm child table metadata
      for (const f of dt.fields ?? []) {
        if (isTableField(f) && f.options) ensureLoaded(String(f.options)).catch(() => undefined)
      }
    } else {
      const d = await getDoc(props.doctype, props.name)
      doc.value = { ...d, docstatus: Number(d.docstatus ?? 0) }
      isExisting.value = true
      for (const f of dt.fields ?? []) {
        if (isTableField(f) && f.options) ensureLoaded(String(f.options)).catch(() => undefined)
        // Ensure child arrays exist so the grid renders.
        if (isTableField(f) && !Array.isArray(doc.value[f.fieldname])) doc.value[f.fieldname] = []
      }
    }
  } catch (e) {
    loadError.value = e instanceof ApiError ? e.message : 'Failed to load record'
    toast.error(loadError.value)
  } finally {
    loading.value = false
  }
}

async function loadVersions(force = false) {
  if (!isExisting.value || !props.name) return
  if (versionsLoaded.value && !force) return
  versionsLoading.value = true
  try {
    versions.value = await listVersions(props.doctype, props.name)
    versionsLoaded.value = true
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to load versions')
  } finally {
    versionsLoading.value = false
  }
}

watch(tab, (t) => {
  if (t === 'versions') loadVersions()
})

/* ---------------- payload ---------------- */

/** Only send editable data fields (plus identity fields) — never layout or read-only system fields. */
function buildPayload(): Doc {
  const dt = docType.value
  const out: Doc = { doctype: props.doctype }
  if (!dt) return out

  if (isExisting.value && props.name) out.name = props.name

  for (const f of dt.fields ?? []) {
    if (isLayoutField(f)) continue
    if (['HTML', 'Heading', 'Button'].includes(f.fieldtype)) continue
    if (f.fieldtype === 'Fold') continue
    // Read-only fields belonging to a submitted doc are server-managed.
    if (isReadOnlyDoc.value && isReadOnly(f) && !flag(f.allow_on_submit)) continue
    if (flag(f.read_only)) continue

    const v = doc.value[f.fieldname]

    if (isTableField(f)) {
      const rows = Array.isArray(v) ? (v as ChildRow[]) : []
      out[f.fieldname] = rows.map((r, idx) => {
        const row: ChildRow = { ...r, doctype: String(f.options || r.doctype || '') }
        // strip UI-only keys, keep stored fields
        delete row.__ui
        if (row.docstatus === undefined) row.docstatus = 0
        row.idx = idx + 1
        return row
      })
      continue
    }

    if (f.fieldtype === 'Check') {
      out[f.fieldname] = v === 1 || v === true || v === '1' ? 1 : 0
      continue
    }

    if (v === undefined) {
      out[f.fieldname] = null
      continue
    }
    out[f.fieldname] = v
  }
  return out
}

function validate(): boolean {
  for (const k of Object.keys(fieldErrors)) delete fieldErrors[k]
  let ok = true
  for (const f of dataFields.value) {
    if (!visible(f) || isReadOnly(f) || isTable(f)) continue
    if (!isReqd(f)) continue
    const v = doc.value[f.fieldname]
    const empty = v === null || v === undefined || v === '' || (Array.isArray(v) && v.length === 0)
    if (empty) {
      fieldErrors[f.fieldname] = 'This field is required.'
      ok = false
    }
  }
  if (!ok) toast.warning('Please fill the required fields')
  return ok
}

async function refreshAfter(action: () => Promise<Doc>) {
  const fresh = await action()
  if (fresh && typeof fresh === 'object' && (fresh as Doc).name) {
    doc.value = { ...(fresh as Doc), docstatus: Number((fresh as Doc).docstatus ?? 0) }
  } else if (props.name) {
    const d = await getDoc(props.doctype, props.name)
    doc.value = { ...d, docstatus: Number(d.docstatus ?? 0) }
  }
  versionsLoaded.value = false
}

async function save() {
  if (isReadOnlyDoc.value) {
    toast.info('Submitted documents are read-only. Cancel it to make changes.')
    return
  }
  if (!validate()) return
  saving.value = true
  try {
    const payload = buildPayload()
    if (isExisting.value && props.name) {
      await refreshAfter(() => updateDoc(props.doctype, props.name!, payload))
      toast.success(`${props.name} saved`)
    } else {
      const created = await createDoc(props.doctype, payload)
      const newName = created?.name
      toast.success(`${newName || props.doctype} created`)
      if (newName) {
        isExisting.value = true
        router.replace(paths.docForm(props.doctype, newName))
        // Ensure child metadata remains, then load the canonical doc.
        await load()
      } else {
        await load()
      }
    }
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to save')
  } finally {
    saving.value = false
  }
}

async function doSubmit() {
  if (!props.name) return
  const requiredOk = validate()
  if (!requiredOk) return
  busy.value = 'submit'
  try {
    // Persist latest edits first, then submit (matching Desk behaviour).
    const payload = buildPayload()
    await updateDoc(props.doctype, props.name, payload)
    await refreshAfter(() => submitDoc(props.doctype, props.name!))
    toast.success(`${props.name} submitted`)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to submit')
  } finally {
    busy.value = null
  }
}

async function doCancel() {
  if (!props.name) return
  if (!window.confirm(`Cancel ${props.name}? Cancelled documents can be amended later.`)) return
  busy.value = 'cancel'
  try {
    await refreshAfter(() => cancelDoc(props.doctype, props.name!))
    toast.success(`${props.name} cancelled`)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to cancel')
  } finally {
    busy.value = null
  }
}

async function doDelete() {
  if (!props.name) return
  if (!window.confirm(`Delete ${props.name}? This cannot be undone.`)) return
  busy.value = 'delete'
  try {
    await deleteDoc(props.doctype, props.name)
    toast.success(`${props.name} deleted`)
    router.push(paths.docList(props.doctype))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Failed to delete')
  } finally {
    busy.value = null
  }
}

/* ---------------- versions ---------------- */

interface VersionSummary {
  added: string[]
  changed: string[]
  removed: string[]
  raw: Record<string, unknown> | null
}

function parseVersionData(v: Version): VersionSummary {
  let raw: Record<string, unknown> | null = null
  if (typeof v.data === 'string') {
    try {
      const parsed = JSON.parse(v.data)
      raw = parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null
    } catch {
      raw = null
    }
  } else if (v.data && typeof v.data === 'object') {
    raw = v.data as Record<string, unknown>
  }
  if (!raw) return { added: [], changed: [], removed: [], raw: null }

  const keys = (x: unknown): string[] => (Array.isArray(x) ? x.map((k) => String(k)) : x && typeof x === 'object' ? Object.keys(x) : [])
  const changed = keys(raw.changed)
  const added = keys(raw.added)
  const removed = keys(raw.removed)
  if (changed.length === 0 && added.length === 0 && removed.length === 0) {
    // Some backends store the full doc snapshot instead of a diff.
    const snapshotKeys = Object.keys(raw).filter((k) => !['name', 'doctype', 'modified', 'creation', 'owner', 'modified_by', 'idx', 'docstatus'].includes(k))
    return { added: [], changed: snapshotKeys.slice(0, 8), removed: [], raw }
  }
  return { added, changed, removed, raw }
}

function versionSummary(v: Version): VersionSummary {
  return parseVersionData(v)
}

const breadcrumbs = computed(() => [
  { label: 'DocTypes', to: '/doctypes' },
  { label: props.doctype, to: `/doctypes/${props.doctype}` },
  { label: isExisting.value ? String(props.name) : 'New' },
])

const statusKind = computed<'draft' | 'submitted' | 'cancelled'>(() =>
  docstatus.value === 1 ? 'submitted' : docstatus.value === 2 ? 'cancelled' : 'draft',
)

function openList() {
  router.push(paths.docList(props.doctype))
}

/** Static class maps — Tailwind cannot see dynamically concatenated class names. */
const COL_SPAN: Record<number, string> = {
  1: 'md:col-span-1',
  2: 'md:col-span-2',
  3: 'md:col-span-3',
  4: 'md:col-span-4',
  5: 'md:col-span-5',
  6: 'md:col-span-6',
  7: 'md:col-span-7',
  8: 'md:col-span-8',
  9: 'md:col-span-9',
  10: 'md:col-span-10',
  11: 'md:col-span-11',
  12: 'md:col-span-12',
}
function spanClass(span: number): string {
  return COL_SPAN[span] ?? 'md:col-span-6'
}

function htmlFieldSpan(span: number): string {
  return span >= 12 ? 'md:col-span-12' : spanClass(span)
}

onMounted(load)
watch(
  () => [props.doctype, props.name],
  () => {
    isExisting.value = false
    versionsLoaded.value = false
    versions.value = []
    tab.value = 'details'
    load()
  },
)
</script>

<template>
  <div>
    <PageHeader :title="displayName" :breadcrumbs="breadcrumbs" :subtitle="titleValue && titleValue !== displayName ? titleValue : undefined">
      <template #badges>
        <StatusPill :kind="statusKind" :label="docstatusLabel(docstatus)" />
      </template>
      <template #actions>
        <AppButton size="sm" @click="openList">
          <template #icon><AppIcon name="list" :size="13" /></template>
          View List
        </AppButton>
        <AppButton
          v-if="isExisting"
          size="sm"
          variant="danger"
          :disabled="docstatus === 1"
          :loading="busy === 'delete'"
          :title="docstatus === 1 ? 'Cannot delete a submitted document' : 'Delete'"
          @click="doDelete"
        >
          <template #icon><AppIcon name="trash" :size="13" /></template>
          Delete
        </AppButton>
        <AppButton v-if="submittable && isExisting && docstatus === 0" size="sm" :loading="busy === 'submit'" @click="doSubmit">
          <template #icon><AppIcon name="send" :size="13" /></template>
          Submit
        </AppButton>
        <AppButton v-if="submittable && isExisting && docstatus === 1" size="sm" :loading="busy === 'cancel'" @click="doCancel">
          <template #icon><AppIcon name="x" :size="13" /></template>
          Cancel Document
        </AppButton>
        <AppButton variant="primary" size="sm" :loading="saving" :disabled="isReadOnlyDoc" @click="save">
          <template #icon><AppIcon name="check" :size="13" /></template>
          Save
        </AppButton>
      </template>
      <template #tabs>
        <div class="flex gap-1">
          <button
            :class="[
              '-mb-px border-b-2 px-3 py-2 text-[12.5px] font-medium transition-colors',
              tab === 'details' ? 'border-primary text-primary' : 'border-transparent text-muted hover:border-line hover:text-ink',
            ]"
            @click="tab = 'details'"
          >
            Details
          </button>
          <button
            v-if="isExisting"
            :class="[
              '-mb-px border-b-2 px-3 py-2 text-[12.5px] font-medium transition-colors',
              tab === 'versions' ? 'border-primary text-primary' : 'border-transparent text-muted hover:border-line hover:text-ink',
            ]"
            @click="tab = 'versions'"
          >
            Versions
          </button>
        </div>
      </template>
    </PageHeader>

    <div class="mx-auto w-full max-w-[1400px] px-6 py-5">
      <div v-if="loading" class="flex items-center gap-2 py-16 text-[13px] text-muted">
        <svg class="animate-spin" width="14" height="14" viewBox="0 0 24 24" fill="none">
          <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="3" opacity="0.25" />
          <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
        </svg>
        Loading record…
      </div>

      <div v-else-if="loadError" class="flex flex-col items-center gap-3 py-16 text-center">
        <div class="flex h-10 w-10 items-center justify-center rounded-full bg-danger-bg text-danger">
          <AppIcon name="alert" :size="20" />
        </div>
        <p class="text-[13px] font-medium text-ink">Could not load record</p>
        <p class="max-w-md text-[12px] text-muted">{{ loadError }}</p>
        <div class="flex gap-2">
          <AppButton size="sm" @click="load">Retry</AppButton>
          <AppButton size="sm" variant="ghost" @click="openList">Back to list</AppButton>
        </div>
      </div>

      <!-- ============ DETAILS ============ -->
      <template v-else-if="tab === 'details'">
        <div v-if="isReadOnlyDoc" class="mb-4 flex items-start gap-2.5 rounded-md border border-ok/30 bg-ok-bg px-3.5 py-2.5 text-[12px] text-ink-soft">
          <span class="mt-0.5 text-ok"><AppIcon name="lock" :size="14" /></span>
          <span>This document is <b>Submitted</b> and is read-only. Use “Cancel Document” to revert it.</span>
        </div>

        <!-- meta strip -->
        <div v-if="isExisting" class="mb-4 flex flex-wrap gap-x-6 gap-y-1 text-[11.5px] text-muted">
          <span>Owner <span class="text-ink-soft">{{ doc.owner || '—' }}</span></span>
          <span>Created <span class="tabular-nums text-ink-soft">{{ formatDateTime(doc.creation) || '—' }}</span></span>
          <span>Modified <span class="tabular-nums text-ink-soft">{{ formatDateTime(doc.modified) || '—' }}</span></span>
          <span v-if="doc.amended_from">Amended from <span class="font-mono text-ink-soft">{{ doc.amended_from }}</span></span>
        </div>

        <div v-if="hasTabs" class="mb-3 flex flex-wrap gap-1 overflow-x-auto border-b border-line">
          <button
            v-for="(t, ti) in layout"
            :key="t.key"
            :class="[
              '-mb-px whitespace-nowrap border-b-2 px-3 py-1.5 text-[12px] font-medium transition-colors',
              activeDocTab === ti ? 'border-primary text-ink' : 'border-transparent text-muted hover:text-ink',
            ]"
            @click="activeDocTab = ti"
          >
            {{ t.label || 'Details' }}
          </button>
        </div>

        <div class="space-y-4">
          <div v-for="(t, ti) in layout" v-show="!hasTabs || activeDocTab === ti" :key="t.key" class="layout-tab-panel space-y-4">
            <section
              v-for="s in t.sections"
              :key="s.key"
              class="overflow-hidden rounded-lg border border-line bg-white"
            >
              <header
                v-if="s.label || s.collapsible"
                class="flex items-center justify-between border-b border-line bg-[#fafbfc] px-4 py-2"
                :class="s.collapsible ? 'cursor-pointer select-none' : ''"
                @click="s.collapsible && (collapsedSections[s.key] = !collapsedSections[s.key])"
              >
                <h3 class="text-[12px] font-semibold uppercase tracking-[0.4px] text-ink-soft">{{ s.label || 'Details' }}</h3>
                <button
                  v-if="s.collapsible"
                  class="rounded p-0.5 text-muted hover:text-ink"
                  :aria-expanded="!collapsedSections[s.key]"
                >
                  <AppIcon :name="collapsedSections[s.key] ? 'chevron-right' : 'chevron-down'" :size="14" />
                </button>
              </header>

              <div
                v-show="!s.collapsible || !collapsedSections[s.key]"
                class="grid grid-cols-1 gap-x-8 gap-y-3.5 px-4 py-4 md:grid-cols-12"
              >
                <template v-for="col in s.columns" :key="col.key">
                  <template v-for="f in col.fields" :key="f.fieldname">
                    <!-- HTML / Heading -->
                    <div v-if="f.fieldtype === 'HTML'" :class="['min-w-0 text-[12.5px] text-ink-soft', htmlFieldSpan(col.span)]">
                      <div v-html="String(f.options || '')" />
                    </div>
                    <div v-else-if="f.fieldtype === 'Heading'" class="md:col-span-12 border-b border-line-soft pb-1 pt-1">
                      <span class="text-[12.5px] font-semibold text-ink">{{ f.label }}</span>
                    </div>

                    <!-- Child table spans full width -->
                    <div v-else-if="isTable(f)" class="md:col-span-12">
                      <ChildTable
                        :field="f"
                        :model-value="tableRows(f)"
                        :child-meta="childMeta(String(f.options || ''))"
                        :disabled="isReadOnly(f)"
                        @update:model-value="(rows: ChildRow[]) => setTableRows(f, rows)"
                      />
                    </div>

                    <div v-else :class="['min-w-0', spanClass(col.span === 12 ? 6 : col.span)]">
                      <label class="mb-1 flex items-center gap-1 text-[12px] font-medium text-ink-soft">
                        <span class="truncate">{{ f.label || f.fieldname }}</span>
                        <span v-if="isReqd(f)" class="text-danger">*</span>
                        <span v-if="f.fieldtype === 'Link' && f.options" class="ml-auto shrink-0 text-[10.5px] font-normal text-faint">→ {{ f.options }}</span>
                      </label>
                      <DocFieldInput
                        :field="f"
                        :model-value="fieldValue(f)"
                        :disabled="isReadOnly(f)"
                        :error="fieldErrors[f.fieldname]"
                        @update:model-value="(v: unknown) => setValue(f, v)"
                      />
                      <p v-if="fieldErrors[f.fieldname]" class="mt-1 text-[11px] text-danger">{{ fieldErrors[f.fieldname] }}</p>
                      <p v-else-if="f.description" class="mt-1 text-[11px] text-faint">{{ f.description }}</p>
                    </div>
                  </template>
                </template>
              </div>
            </section>
          </div>

          <div v-if="activeLayoutTab.sections.length === 0" class="rounded-lg border border-line bg-white px-6 py-12 text-center text-[12.5px] text-muted">
            This DocType has no fields defined yet.
            <RouterLink :to="`/doctypes/${doctype}`" class="ml-1 text-primary hover:underline">Add fields in the builder</RouterLink>.
          </div>
        </div>

        <div class="mt-5 flex items-center justify-end gap-2">
          <AppButton @click="openList">Back to List</AppButton>
          <AppButton variant="primary" :loading="saving" :disabled="isReadOnlyDoc" @click="save">Save</AppButton>
        </div>
      </template>

      <!-- ============ VERSIONS ============ -->
      <template v-else>
        <div v-if="versionsLoading" class="flex items-center gap-2 py-16 text-[13px] text-muted">
          <svg class="animate-spin" width="14" height="14" viewBox="0 0 24 24" fill="none">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="3" opacity="0.25" />
            <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
          Loading versions…
        </div>
        <div v-else-if="versions.length === 0" class="flex flex-col items-center gap-2 rounded-lg border border-line bg-white px-6 py-14 text-center">
          <div class="flex h-10 w-10 items-center justify-center rounded-lg bg-primary-light text-primary">
            <AppIcon name="history" :size="20" />
          </div>
          <p class="text-[13px] font-medium text-ink">No versions recorded</p>
          <p class="max-w-sm text-[12px] text-muted">Changes to this document will appear here once tracking is enabled.</p>
        </div>
        <ol v-else class="relative space-y-0">
          <li v-for="(v, i) in versions" :key="v.name || i" class="relative flex gap-3 pb-5">
            <div class="relative flex flex-col items-center">
              <span class="mt-1 flex h-6 w-6 items-center justify-center rounded-full bg-primary-light text-[10px] font-semibold text-primary">
                {{ (v.owner || '?').slice(0, 1).toUpperCase() }}
              </span>
              <span v-if="i < versions.length - 1" class="mt-1 w-px flex-1 bg-line" />
            </div>
            <div class="min-w-0 flex-1 rounded-lg border border-line bg-white px-3.5 py-2.5">
              <div class="flex flex-wrap items-baseline gap-x-2">
                <span class="text-[12.5px] font-medium text-ink">{{ v.owner || 'Unknown' }}</span>
                <span class="text-[11.5px] tabular-nums text-faint">{{ formatDateTime(v.creation) }}</span>
              </div>
              <div class="mt-1.5 space-y-1 text-[11.5px]">
                <p v-if="versionSummary(v).added.length" class="text-ok">Added: <span class="font-mono">{{ versionSummary(v).added.join(', ') }}</span></p>
                <p v-if="versionSummary(v).changed.length" class="text-ink-soft">Changed: <span class="font-mono">{{ versionSummary(v).changed.join(', ') }}</span></p>
                <p v-if="versionSummary(v).removed.length" class="text-danger">Removed: <span class="font-mono">{{ versionSummary(v).removed.join(', ') }}</span></p>
                <p v-if="!versionSummary(v).added.length && !versionSummary(v).changed.length && !versionSummary(v).removed.length" class="text-faint">No field changes recorded.</p>
              </div>
            </div>
          </li>
        </ol>
      </template>
    </div>
  </div>
</template>
