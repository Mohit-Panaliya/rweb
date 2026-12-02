<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import PageHeader from '../components/PageHeader.vue'
import { Button, TextInput } from 'frappe-ui'
import StatusPill from '../components/StatusPill.vue'
import {
  ApiError,
  changePassword,
  fetchApiKeys,
  listSessions,
  revokeSession,
  type SessionInfo,
} from '../api'
import { auth } from '../auth'
import { toast } from '../toast'

const form = reactive({ oldPassword: '', newPassword: '', confirm: '' })
const saving = ref(false)

const sessions = ref<SessionInfo[]>([])
const currentSid = ref<string | null>(null)
const keys = ref<{ api_key: string; api_secret: string } | null>(null)
const keysLoading = ref(false)

async function savePassword() {
  if (form.newPassword.length < 8) {
    toast.error('New password must be at least 8 characters')
    return
  }
  if (form.newPassword !== form.confirm) {
    toast.error('New passwords do not match')
    return
  }
  saving.value = true
  try {
    await changePassword(form.oldPassword, form.newPassword)
    toast.success('Password updated')
    form.oldPassword = ''
    form.newPassword = ''
    form.confirm = ''
    await loadSessions()
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Could not update password')
  } finally {
    saving.value = false
  }
}

async function loadSessions() {
  try {
    const result = await listSessions()
    sessions.value = result.data
    currentSid.value = result.current
  } catch {
    /* sessions are informational; ignore failures */
  }
}

async function revoke(sid: string) {
  try {
    await revokeSession(sid)
    toast.success('Session revoked')
    await loadSessions()
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Could not revoke session')
  }
}

async function revealKeys() {
  keysLoading.value = true
  try {
    keys.value = await fetchApiKeys()
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Could not load API keys')
  } finally {
    keysLoading.value = false
  }
}

onMounted(loadSessions)
</script>

<template>
  <div>
    <PageHeader title="Settings" subtitle="Account, password, sessions and API access" />

    <div class="mx-auto w-full max-w-3xl space-y-4 px-6 py-5">
      <!-- Profile -->
      <section class="rounded-8 border border-outline-gray-1 bg-surface-white p-5">
        <div class="flex items-center gap-2">
          <span class="lucide-user size-4 text-ink-gray-5" />
          <h2 class="text-base font-medium text-ink-gray-9">Profile</h2>
        </div>
        <dl class="mt-3 grid grid-cols-[110px_1fr] gap-x-3 gap-y-2 text-sm">
          <dt class="text-ink-gray-5">Name</dt>
          <dd class="text-ink-gray-9">{{ auth.user?.name || '—' }}</dd>
          <dt class="text-ink-gray-5">Email</dt>
          <dd class="text-ink-gray-9">{{ auth.user?.email || '—' }}</dd>
          <dt class="text-ink-gray-5">Roles</dt>
          <dd class="flex flex-wrap gap-1">
            <StatusPill v-for="role in auth.user?.roles ?? []" :key="role" kind="blue" :dot="false" :label="role" />
            <span v-if="!(auth.user?.roles ?? []).length" class="text-ink-gray-4">—</span>
          </dd>
        </dl>
      </section>

      <!-- Password -->
      <section class="rounded-8 border border-outline-gray-1 bg-surface-white p-5">
        <div class="flex items-center gap-2">
          <span class="lucide-lock size-4 text-ink-gray-5" />
          <h2 class="text-base font-medium text-ink-gray-9">Change password</h2>
        </div>
        <form class="mt-3 grid gap-3 sm:grid-cols-3" @submit.prevent="savePassword">
          <TextInput
            v-model="form.oldPassword"
            label="Current password"
            type="password"
            size="sm"
            variant="outline"
            autocomplete="current-password"
          />
          <TextInput
            v-model="form.newPassword"
            label="New password"
            type="password"
            size="sm"
            variant="outline"
            autocomplete="new-password"
          />
          <TextInput
            v-model="form.confirm"
            label="Confirm new password"
            type="password"
            size="sm"
            variant="outline"
            autocomplete="new-password"
          />
          <div class="sm:col-span-3">
            <Button type="submit" theme="gray" variant="solid" size="sm" label="Update password" :loading="saving" :disabled="saving" />
            <p class="mt-1.5 text-xs text-ink-gray-4">At least 8 characters. Other sessions are signed out.</p>
          </div>
        </form>
      </section>

      <!-- Sessions -->
      <section class="rounded-8 border border-outline-gray-1 bg-surface-white">
        <div class="flex items-center justify-between border-b border-outline-gray-1 px-5 py-3">
          <div class="flex items-center gap-2">
            <span class="lucide-history size-4 text-ink-gray-5" />
            <h2 class="text-base font-medium text-ink-gray-9">Sessions</h2>
          </div>
          <Button theme="gray" variant="subtle" size="sm" icon-left="lucide-refresh-cw" label="Refresh" @click="loadSessions" />
        </div>
        <div v-if="!sessions.length" class="px-5 py-6 text-center text-sm text-ink-gray-5">
          No active sessions.
        </div>
        <ul v-else class="divide-y divide-outline-gray-1">
          <li v-for="s in sessions" :key="s.sid" class="flex items-center gap-3 px-5 py-2.5">
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm text-ink-gray-9">{{ s.user_agent || 'Unknown client' }}</p>
              <p class="text-xs text-ink-gray-4">Started {{ s.created }}</p>
            </div>
            <StatusPill v-if="s.sid === currentSid" kind="indigo" :dot="false" label="Current" />
            <Button v-else theme="red" variant="subtle" size="sm" label="Revoke" @click="revoke(s.sid)" />
          </li>
        </ul>
      </section>

      <!-- API keys -->
      <section class="rounded-8 border border-outline-gray-1 bg-surface-white p-5">
        <div class="flex items-center gap-2">
          <span class="lucide-key-round size-4 text-ink-gray-5" />
          <h2 class="text-base font-medium text-ink-gray-9">API access</h2>
        </div>
        <p class="mt-1 text-sm text-ink-gray-5">
          Use <code class="rounded-4 bg-surface-gray-2 px-1 py-0.5 text-xs">Authorization: token &lt;key&gt;:&lt;secret&gt;</code> from scripts and integrations.
        </p>
        <div v-if="keys" class="mt-3 grid gap-2 sm:grid-cols-2">
          <label class="block">
            <span class="mb-1 block text-xs font-medium text-ink-gray-5">API key</span>
            <input :value="keys.api_key" readonly class="h-7 w-full rounded-4 border border-outline-gray-2 bg-surface-gray-1 px-2 font-mono text-xs text-ink-gray-7" />
          </label>
          <label class="block">
            <span class="mb-1 block text-xs font-medium text-ink-gray-5">API secret</span>
            <input :value="keys.api_secret" readonly class="h-7 w-full rounded-4 border border-outline-gray-2 bg-surface-gray-1 px-2 font-mono text-xs text-ink-gray-7" />
          </label>
        </div>
        <Button v-else theme="gray" variant="subtle" size="sm" class="mt-3" :disabled="keysLoading" :loading="keysLoading" label="Show API keys" @click="revealKeys" />
      </section>
    </div>
  </div>
</template>
