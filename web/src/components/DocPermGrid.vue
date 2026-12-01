<script setup lang="ts">
import AppButton from './AppButton.vue'
import AppIcon from './AppIcon.vue'
import { INPUT_CLASS } from './styles'
import type { DocPerm } from '../api'
import { ROLES } from '../utils'

const props = defineProps<{
  modelValue: DocPerm[]
}>()
const emit = defineEmits<{ (e: 'update:modelValue', perms: DocPerm[]): void }>()

const FLAGS: { key: keyof DocPerm; label: string }[] = [
  { key: 'read', label: 'Read' },
  { key: 'write', label: 'Write' },
  { key: 'create', label: 'Create' },
  { key: 'delete', label: 'Delete' },
  { key: 'submit', label: 'Submit' },
  { key: 'cancel', label: 'Cancel' },
  { key: 'amend', label: 'Amend' },
]

function isOn(v: unknown) {
  return v === 1 || v === true || v === '1'
}

function update(idx: number, patch: Partial<DocPerm>) {
  const next = props.modelValue.map((p, i) => (i === idx ? { ...p, ...patch } : p))
  emit('update:modelValue', next)
}

function toggle(idx: number, key: keyof DocPerm) {
  update(idx, { [key]: isOn(props.modelValue[idx][key]) ? 0 : 1 } as Partial<DocPerm>)
}

function setIfOwner(idx: number, v: boolean) {
  update(idx, { if_owner: v ? 1 : 0 })
}

function addRole() {
  const used = new Set(props.modelValue.map((p) => p.role))
  const role = ROLES.find((r) => !used.has(r)) || ''
  emit('update:modelValue', [
    ...props.modelValue,
    {
      role,
      permlevel: 0,
      read: 1,
      write: 0,
      create: 0,
      delete: 0,
      submit: 0,
      cancel: 0,
      amend: 0,
      if_owner: 0,
    },
  ])
}

function removeRole(idx: number) {
  emit(
    'update:modelValue',
    props.modelValue.filter((_, i) => i !== idx),
  )
}

const permlevels = Array.from({ length: 10 }, (_, i) => String(i))
</script>

<template>
  <div>
    <div v-if="modelValue.length === 0" class="mb-4 flex items-start gap-2.5 rounded-md border border-primary-border bg-primary-light px-3.5 py-3">
      <span class="mt-0.5 text-primary"><AppIcon name="info" :size="15" /></span>
      <div class="text-[12.5px] leading-relaxed text-ink-soft">
        <p class="font-medium text-ink">No role permissions defined</p>
        <p>Administrator bypasses permissions. Add a role with <span class="rounded bg-white px-1 font-mono text-[11px]">All</span> for everyone.</p>
      </div>
    </div>

    <div class="overflow-x-auto rounded-lg border border-line bg-white">
      <table class="w-full border-collapse text-[12.5px]">
        <thead>
          <tr class="border-b border-line bg-[#fafbfc] text-[11px] font-semibold uppercase tracking-[0.3px] text-muted">
            <th class="w-[200px] px-3 py-2 text-left font-semibold">Role</th>
            <th v-for="f in FLAGS" :key="f.key" class="px-2 py-2 text-center font-semibold">{{ f.label }}</th>
            <th class="px-2 py-2 text-center font-semibold">If Owner</th>
            <th class="px-2 py-2 text-center font-semibold">Permlevel</th>
            <th class="w-9 px-2 py-2"></th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(p, idx) in modelValue" :key="idx" class="border-b border-line-soft last:border-0 hover:bg-[#fafbfc]">
            <td class="px-3 py-1.5">
              <input
                v-model="p.role"
                list="rweb-roles"
                :class="[INPUT_CLASS, 'h-7 text-[12px]']"
                placeholder="Role name"
                @change="update(idx, { role: ($event.target as HTMLInputElement).value })"
              />
            </td>
            <td v-for="f in FLAGS" :key="f.key" class="px-2 py-1.5 text-center">
              <button
                type="button"
                :class="[
                  'mx-auto flex h-[18px] w-[18px] items-center justify-center rounded-[4px] border transition-colors',
                  isOn(p[f.key]) ? 'border-primary bg-primary text-white' : 'border-field-border bg-white hover:border-primary/50',
                ]"
                :aria-pressed="isOn(p[f.key])"
                :aria-label="f.label"
                @click="toggle(idx, f.key)"
              >
                <svg v-if="isOn(p[f.key])" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round">
                  <path d="m4 12 5 5L20 6" />
                </svg>
              </button>
            </td>
            <td class="px-2 py-1.5 text-center">
              <input
                type="checkbox"
                class="h-[15px] w-[15px] cursor-pointer rounded border border-field-border accent-primary"
                :checked="isOn(p.if_owner)"
                @change="setIfOwner(idx, ($event.target as HTMLInputElement).checked)"
              />
            </td>
            <td class="px-2 py-1.5 text-center">
              <select
                :value="String(p.permlevel ?? 0)"
                class="h-7 w-[60px] rounded-md border border-field-border bg-white px-1 text-center text-[12px] outline-none focus:border-primary"
                @change="update(idx, { permlevel: Number(($event.target as HTMLSelectElement).value) })"
              >
                <option v-for="l in permlevels" :key="l" :value="l">{{ l }}</option>
              </select>
            </td>
            <td class="px-2 py-1.5 text-center">
              <button
                type="button"
                class="rounded p-1 text-faint hover:bg-danger-bg hover:text-danger"
                title="Remove role"
                @click="removeRole(idx)"
              >
                <AppIcon name="trash" :size="13" />
              </button>
            </td>
          </tr>
        </tbody>
      </table>
      <div v-if="modelValue.length === 0" class="px-3 py-4 text-center text-[12px] text-faint">
        No roles yet — add one below.
      </div>
    </div>

    <datalist id="rweb-roles">
      <option v-for="r in ROLES" :key="r" :value="r" />
    </datalist>

    <div class="mt-3">
      <AppButton size="sm" @click="addRole">
        <template #icon><AppIcon name="plus" :size="13" /></template>
        Add Role
      </AppButton>
    </div>
  </div>
</template>
