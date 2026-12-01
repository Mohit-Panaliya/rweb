<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import AppButton from './AppButton.vue'
import AppIcon from './AppIcon.vue'
import CheckBox from './CheckBox.vue'
import SelectInput from './SelectInput.vue'
import TextInput from './TextInput.vue'
import { INPUT_CLASS, TEXTAREA_CLASS } from './styles'
import type { DocField } from '../api'
import { FIELD_TYPE_GROUPS, isLayoutField, isSnakeCase, titleCaseFromFieldname } from '../utils'

const props = defineProps<{
  open: boolean
  /** the field being edited, or null when adding */
  field: DocField | null
  /** all existing fields (excluding the one being edited) for duplicate checks */
  existingFieldnames: string[]
  mode: 'add' | 'edit'
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'save', field: DocField): void
}>()

const LAYOUT_TYPES = ['Section Break', 'Column Break', 'Tab Break', 'HTML', 'Heading']
const NO_OPTIONS_TYPES = ['Data', 'Text', 'Small Text', 'Long Text', 'Text Editor', 'Markdown Editor', 'HTML Editor', 'Code', 'JSON', 'Int', 'Float', 'Currency', 'Percent', 'Date', 'Datetime', 'Time', 'Check', 'Password', 'Color', 'Attach', 'Attach Image', 'Image', 'Barcode', 'Phone', 'Geolocation', 'Duration', 'Rating', 'Fold', 'Button']

function blank(): DocField {
  return {
    fieldname: '',
    label: '',
    fieldtype: 'Data',
    options: '',
    reqd: 0,
    unique: 0,
    read_only: 0,
    hidden: 0,
    in_list_view: 0,
    in_standard_filter: 0,
    allow_on_submit: 0,
    non_negative: 0,
    default: '',
    permlevel: 0,
    depends_on: '',
    mandatory_depends_on: '',
    fetch_from: '',
    description: '',
    placeholder: '',
    columns: 0,
  }
}

type Form = DocField & { _optionsEnabled?: boolean }

const form = reactive<Form>(blank())
const errors = reactive<Record<string, string>>({})
const labelTouched = ref(false)

function resetFromField(f: DocField | null) {
  Object.assign(form, blank(), f ? JSON.parse(JSON.stringify(f)) : {})
  for (const k of Object.keys(errors)) delete errors[k]
  labelTouched.value = !!(f && f.label)
}

watch(
  () => [props.open, props.field, props.mode],
  () => {
    if (props.open) resetFromField(props.field)
  },
  { immediate: true },
)

const isLayout = computed(() => ['Section Break', 'Column Break', 'Tab Break'].includes(form.fieldtype))
const isStaticLayout = computed(() => ['HTML', 'Heading', 'Button'].includes(form.fieldtype))
const noValue = computed(() => isLayout.value || isStaticLayout.value)
const supportsOptions = computed(() => !NO_OPTIONS_TYPES.includes(form.fieldtype))
const isTable = computed(() => form.fieldtype === 'Table' || form.fieldtype === 'Table MultiSelect')

const optionsLabel = computed(() => {
  if (form.fieldtype === 'Select') return 'Options (one per line)'
  if (isTable.value) return 'Child DocType'
  if (form.fieldtype === 'Link') return 'Target DocType'
  if (form.fieldtype === 'Dynamic Link') return 'Link Field (fieldname holding the doctype)'
  return 'Options'
})
const optionsPlaceholder = computed(() => {
  if (form.fieldtype === 'Select') return 'Open\nClosed\nCancelled'
  if (isTable.value || form.fieldtype === 'Link') return 'e.g. Sales Order Item'
  return ''
})

const permlevelOptions = Array.from({ length: 10 }, (_, i) => ({ value: i, label: String(i) }))

function onFieldnameBlur() {
  const fn = (form.fieldname || '').trim()
  if (fn && !labelTouched.value) form.label = titleCaseFromFieldname(fn)
}

function validate(): boolean {
  for (const k of Object.keys(errors)) delete errors[k]
  const fn = (form.fieldname || '').trim()
  form.fieldname = fn
  if (!fn) errors.fieldname = 'Fieldname is required.'
  else if (!isSnakeCase(fn)) errors.fieldname = 'Use snake_case: lowercase letters, digits and underscores, starting with a letter.'
  else if (props.existingFieldnames.includes(fn)) errors.fieldname = 'A field with this name already exists.'

  if (!form.fieldtype) errors.fieldtype = 'Fieldtype is required.'
  if ((isTable.value || form.fieldtype === 'Link') && !(form.options || '').trim()) {
    errors.options = isTable.value ? 'Child DocType is required for a Table.' : 'Target DocType is required for a Link.'
  }
  if (form.fieldtype === 'Select' && !(form.options || '').trim()) {
    errors.options = 'Provide at least one option.'
  }
  const pl = Number(form.permlevel ?? 0)
  if (!Number.isInteger(pl) || pl < 0 || pl > 9) errors.permlevel = 'Permlevel must be between 0 and 9.'

  return Object.keys(errors).length === 0
}

function save() {
  if (!validate()) return
  const out: DocField = {
    fieldname: form.fieldname.trim(),
    fieldtype: form.fieldtype,
    label: (form.label || '').trim() || titleCaseFromFieldname(form.fieldname),
  }
  if (form.options) out.options = form.options
  if (form.default !== '' && form.default !== undefined && form.default !== null) out.default = form.default
  for (const f of ['reqd', 'unique', 'read_only', 'hidden', 'in_list_view', 'in_standard_filter', 'allow_on_submit', 'non_negative'] as const) {
    out[f] = form[f] ? 1 : 0
  }
  out.permlevel = Number(form.permlevel ?? 0)
  for (const f of ['depends_on', 'mandatory_depends_on', 'fetch_from', 'description', 'placeholder'] as const) {
    if (form[f]) out[f] = form[f]
  }
  if (form.fieldtype === 'Table' || form.fieldtype === 'Table MultiSelect') {
    if (form.columns) out.columns = form.columns
  }
  emit('save', out)
}

function setType(t: string) {
  form.fieldtype = t
  if (['Select'].includes(t) && !form.options) form.options = ''
  if (isLayoutField({ fieldtype: t })) {
    form.reqd = 0
    form.in_list_view = 0
  }
}
</script>

<template>
  <Transition
    enter-active-class="transition-opacity duration-150"
    enter-from-class="opacity-0"
    leave-active-class="transition-opacity duration-100"
    leave-to-class="opacity-0"
  >
    <div v-if="open" class="fixed inset-0 z-50 flex justify-end">
      <div class="absolute inset-0 bg-black/30" @click="emit('close')" />
      <aside class="relative flex h-full w-full max-w-[480px] flex-col bg-white shadow-2xl">
        <header class="flex items-center justify-between border-b border-line px-5 py-3">
          <div>
            <h2 class="text-[14px] font-semibold text-ink">{{ mode === 'add' ? 'Add Field' : 'Edit Field' }}</h2>
            <p class="text-[11.5px] text-muted">{{ mode === 'add' ? 'Define a new field on this DocType' : form.fieldname || 'Field' }}</p>
          </div>
          <button class="rounded p-1 text-muted hover:bg-hover hover:text-ink" aria-label="Close" @click="emit('close')">
            <AppIcon name="x" :size="16" />
          </button>
        </header>

        <div class="flex-1 space-y-3.5 overflow-y-auto px-5 py-4">
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="mb-1 block text-[12px] font-medium text-ink-soft">Fieldname <span class="text-danger">*</span></label>
              <input
                v-model="form.fieldname"
                :class="[INPUT_CLASS, 'font-mono text-[12px]', errors.fieldname ? 'border-danger' : '']"
                placeholder="e.g. customer_name"
                @blur="onFieldnameBlur"
              />
              <p v-if="errors.fieldname" class="mt-1 text-[11px] text-danger">{{ errors.fieldname }}</p>
            </div>
            <div>
              <label class="mb-1 block text-[12px] font-medium text-ink-soft">Label</label>
              <input
                v-model="form.label"
                :class="INPUT_CLASS"
                placeholder="Auto from fieldname"
                @input="labelTouched = true"
              />
            </div>
          </div>

          <div>
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">Fieldtype <span class="text-danger">*</span></label>
            <div class="relative">
              <select
                :class="[INPUT_CLASS, 'cursor-pointer appearance-none pr-7', errors.fieldtype ? 'border-danger' : '']"
                :value="form.fieldtype"
                @change="setType(($event.target as HTMLSelectElement).value)"
              >
                <optgroup v-for="g in FIELD_TYPE_GROUPS" :key="g.group" :label="g.group">
                  <option v-for="t in g.types" :key="g.group + t" :value="t">{{ t }}</option>
                </optgroup>
              </select>
              <svg class="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 text-faint" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m6 9 6 6 6-6" /></svg>
            </div>
            <p v-if="errors.fieldtype" class="mt-1 text-[11px] text-danger">{{ errors.fieldtype }}</p>
          </div>

          <div v-if="LAYOUT_TYPES.includes(form.fieldtype) && form.fieldtype !== 'Section Break' && form.fieldtype !== 'Tab Break'">
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">Column width (fraction, optional)</label>
            <SelectInput v-model="form.columns as number | null" :options="[{ value: 0, label: 'Auto' }, { value: 1, label: 'Full width (1)' }, { value: 2, label: 'Half (2)' }, { value: 3, label: 'Third (3)' }]" />
          </div>

          <div v-if="form.fieldtype === 'HTML'">
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">HTML</label>
            <textarea v-model="form.options" :class="[TEXTAREA_CLASS, 'font-mono text-[12px]']" placeholder="<p>Static content</p>" />
          </div>

          <div v-if="form.fieldtype === 'Heading'">
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">Heading text</label>
            <input v-model="form.label" :class="INPUT_CLASS" placeholder="Section heading" />
          </div>

          <div v-if="supportsOptions">
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">{{ optionsLabel }}</label>
            <textarea
              v-if="form.fieldtype === 'Select'"
              v-model="form.options"
              :class="[TEXTAREA_CLASS, errors.options ? 'border-danger' : '']"
              :placeholder="optionsPlaceholder"
              rows="4"
            />
            <input
              v-else
              v-model="form.options"
              :class="[INPUT_CLASS, errors.options ? 'border-danger' : '']"
              :placeholder="optionsPlaceholder"
            />
            <p v-if="errors.options" class="mt-1 text-[11px] text-danger">{{ errors.options }}</p>
          </div>

          <div v-if="!noValue" class="grid grid-cols-2 gap-3">
            <div>
              <label class="mb-1 block text-[12px] font-medium text-ink-soft">Default</label>
              <input v-model="form.default as string" :class="INPUT_CLASS" placeholder="Default value" />
            </div>
            <div>
              <label class="mb-1 block text-[12px] font-medium text-ink-soft">Permlevel</label>
              <SelectInput v-model="form.permlevel as number" :options="permlevelOptions" />
            </div>
          </div>

          <div v-if="!noValue">
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">Placeholder</label>
            <input v-model="form.placeholder" :class="INPUT_CLASS" placeholder="Input placeholder hint" />
          </div>

          <div v-if="!noValue" class="rounded-md border border-line bg-[#fafbfc] px-3 py-2.5">
            <p class="mb-2 text-[11px] font-semibold uppercase tracking-wide text-faint">Field behaviour</p>
            <div class="grid grid-cols-2 gap-x-4 gap-y-2">
              <CheckBox v-model="form.reqd" label="Required" />
              <CheckBox v-model="form.unique" label="Unique" />
              <CheckBox v-model="form.read_only" label="Read only" />
              <CheckBox v-model="form.hidden" label="Hidden" />
              <CheckBox v-model="form.in_list_view" label="In list view" />
              <CheckBox v-model="form.in_standard_filter" label="In standard filter" />
              <CheckBox v-model="form.allow_on_submit" label="Allow on submit" />
              <CheckBox v-model="form.non_negative" label="Non negative" />
            </div>
          </div>

          <div v-if="!noValue && !['Table', 'Table MultiSelect'].includes(form.fieldtype)" class="space-y-3">
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="mb-1 block text-[12px] font-medium text-ink-soft">Depends on</label>
                <input v-model="form.depends_on" :class="[INPUT_CLASS, 'font-mono text-[12px]']" placeholder="eval:doc.status=='Open'" />
              </div>
              <div>
                <label class="mb-1 block text-[12px] font-medium text-ink-soft">Mandatory depends on</label>
                <input v-model="form.mandatory_depends_on" :class="[INPUT_CLASS, 'font-mono text-[12px]']" placeholder="eval:doc.type=='X'" />
              </div>
            </div>
            <div>
              <label class="mb-1 block text-[12px] font-medium text-ink-soft">Fetch from</label>
              <input v-model="form.fetch_from" :class="[INPUT_CLASS, 'font-mono text-[12px]']" placeholder="item.item_name" />
            </div>
          </div>

          <div>
            <label class="mb-1 block text-[12px] font-medium text-ink-soft">Description</label>
            <input v-model="form.description" :class="INPUT_CLASS" placeholder="Helper text shown under the field" />
          </div>
        </div>

        <footer class="flex items-center justify-end gap-2 border-t border-line bg-[#fafbfc] px-5 py-3">
          <AppButton @click="emit('close')">Cancel</AppButton>
          <AppButton variant="primary" @click="save">{{ mode === 'add' ? 'Add Field' : 'Update Field' }}</AppButton>
        </footer>
      </aside>
    </div>
  </Transition>
</template>
