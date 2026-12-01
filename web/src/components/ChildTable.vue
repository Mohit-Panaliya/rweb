<script setup lang="ts">
import { computed, ref } from 'vue'
import AppIcon from './AppIcon.vue'
import DocFieldInput from './DocFieldInput.vue'
import type { DocField } from '../api'
import { isLayoutField, isTableField } from '../utils'

export type ChildRow = Record<string, unknown> & { doctype?: string }

const props = defineProps<{
  field: DocField
  /** array of child rows stored on the parent doc */
  modelValue: ChildRow[]
  /** metadata of the child doctype (may be undefined while loading) */
  childMeta: { fields: DocField[]; name: string } | undefined
  disabled?: boolean
}>()
const emit = defineEmits<{ (e: 'update:modelValue', v: ChildRow[]): void }>()

const rows = computed<ChildRow[]>(() => (Array.isArray(props.modelValue) ? props.modelValue : []))
const childName = computed(() => String(props.field.options || props.childMeta?.name || ''))

const columns = computed(() => {
  if (!props.childMeta) return []
  return props.childMeta.fields.filter((f) => !isLayoutField(f) && !isTableField(f) && !(f.hidden === 1 || f.hidden === true))
})

const selectIdx = ref<number | null>(null)

function clone(rowsIn: ChildRow[]): ChildRow[] {
  return rowsIn.map((r) => ({ ...r }))
}

function setCell(rowIdx: number, fieldname: string, value: unknown) {
  const next = clone(rows.value)
  if (!next[rowIdx]) return
  next[rowIdx] = { ...next[rowIdx], [fieldname]: value }
  emit('update:modelValue', next)
}

function addRow() {
  if (props.disabled) return
  const next = clone(rows.value)
  const row: ChildRow = { doctype: childName.value, docstatus: 0 }
  for (const c of columns.value) {
    if (c.default !== undefined && c.default !== null) row[c.fieldname] = c.default
  }
  next.push(row)
  emit('update:modelValue', next)
  selectIdx.value = next.length - 1
}

function removeRow(idx: number) {
  const next = clone(rows.value)
  next.splice(idx, 1)
  emit('update:modelValue', next)
  if (selectIdx.value === idx) selectIdx.value = null
}

function moveRow(idx: number, dir: -1 | 1) {
  const j = idx + dir
  if (j < 0 || j >= rows.value.length) return
  const next = clone(rows.value)
  const tmp = next[idx]
  next[idx] = next[j]
  next[j] = tmp
  emit('update:modelValue', next)
}

function cellValue(row: ChildRow, fieldname: string): unknown {
  const v = row[fieldname]
  return v === undefined ? null : v
}

function isReqd(f: DocField) {
  return f.reqd === 1 || f.reqd === true
}
</script>

<template>
  <div class="rounded-md border border-line bg-white">
    <div class="flex items-center justify-between gap-2 border-b border-line bg-[#fafbfc] px-2.5 py-1.5">
      <div class="flex items-center gap-2 text-[11.5px] text-muted">
        <span class="font-medium text-ink-soft">{{ field.label || field.fieldname }}</span>
        <span class="rounded bg-line-soft px-1.5 py-0.5 text-[10.5px] font-medium text-ink-soft">{{ rows.length }} row{{ rows.length === 1 ? '' : 's' }}</span>
        <span v-if="childName" class="font-mono text-[10.5px] text-faint">{{ childName }}</span>
      </div>
      <button
        type="button"
        class="inline-flex h-6 items-center gap-1 rounded border border-field-border bg-white px-2 text-[11.5px] font-medium text-ink-soft hover:bg-hover hover:text-ink disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="disabled || !childMeta"
        @click="addRow"
      >
        <AppIcon name="plus" :size="12" />
        Add Row
      </button>
    </div>

    <div v-if="!childMeta" class="px-3 py-4 text-[12px] text-faint">
      Child DocType “{{ childName }}” could not be loaded.
    </div>

    <div v-else-if="rows.length === 0" class="px-3 py-8 text-center text-[12px] text-faint">
      No rows yet — click “Add Row” to add one.
    </div>

    <div v-else class="overflow-x-auto">
      <table class="w-full border-collapse text-[12px]">
        <thead>
          <tr class="border-b border-line bg-white text-[10.5px] font-semibold uppercase tracking-[0.3px] text-muted">
            <th class="w-8 px-1.5 py-1.5 text-center font-semibold">#</th>
            <th v-for="c in columns" :key="c.fieldname" class="min-w-[130px] px-2 py-1.5 text-left font-semibold">
              {{ c.label || c.fieldname }}
              <span v-if="isReqd(c)" class="text-danger">*</span>
            </th>
            <th class="w-[74px] px-1.5 py-1.5 text-right font-semibold">Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, idx) in rows"
            :key="idx"
            :class="['border-b border-line-soft last:border-0', selectIdx === idx ? 'bg-primary-light/40' : 'hover:bg-[#fafbfc]']"
            @click="selectIdx = idx"
          >
            <td class="px-1.5 py-1 text-center align-middle">
              <button
                type="button"
                class="mx-auto flex h-5 w-5 items-center justify-center rounded text-[10.5px] font-medium tabular-nums text-muted hover:bg-hover hover:text-ink"
                title="Select row"
              >
                {{ idx + 1 }}
              </button>
            </td>
            <td v-for="c in columns" :key="c.fieldname" class="px-2 py-1 align-middle">
              <DocFieldInput
                :field="c"
                :model-value="cellValue(row, c.fieldname)"
                :disabled="disabled"
                @update:model-value="(v: unknown) => setCell(idx, c.fieldname, v)"
              />
            </td>
            <td class="px-1.5 py-1 align-middle">
              <div class="flex justify-end gap-0.5">
                <button
                  type="button"
                  class="rounded p-1 text-faint hover:bg-hover hover:text-ink disabled:opacity-30"
                  title="Move up"
                  :disabled="disabled || idx === 0"
                  @click.stop="moveRow(idx, -1)"
                >
                  <AppIcon name="arrow-up" :size="12" />
                </button>
                <button
                  type="button"
                  class="rounded p-1 text-faint hover:bg-hover hover:text-ink disabled:opacity-30"
                  title="Move down"
                  :disabled="disabled || idx === rows.length - 1"
                  @click.stop="moveRow(idx, 1)"
                >
                  <AppIcon name="arrow-down" :size="12" />
                </button>
                <button
                  type="button"
                  class="rounded p-1 text-faint hover:bg-danger-bg hover:text-danger disabled:opacity-30"
                  title="Delete row"
                  :disabled="disabled"
                  @click.stop="removeRow(idx)"
                >
                  <AppIcon name="trash" :size="12" />
                </button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
