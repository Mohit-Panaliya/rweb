<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ApiError, fetchMe, login } from '../api'
import { hasToken, setToken, setUser } from '../auth'
import { toast } from '../toast'

const router = useRouter()
const route = useRoute()

const email = ref('')
const password = ref('')
const loading = ref(false)
const error = ref<string | null>(null)

onMounted(() => {
  // If a token is already present, skip the form.
  if (hasToken()) router.replace({ name: 'doctype-list' })
  else if (typeof window !== 'undefined' && window.localStorage.getItem('rweb_last_email')) {
    email.value = window.localStorage.getItem('rweb_last_email') || ''
  }
})

async function onSubmit() {
  error.value = null
  if (!email.value.trim() || !password.value) {
    error.value = 'Please enter your email and password.'
    return
  }
  loading.value = true
  try {
    const res = await login(email.value.trim(), password.value)
    setToken(res.token)
    try {
      window.localStorage.setItem('rweb_last_email', email.value.trim())
    } catch {
      /* ignore */
    }
    try {
      const me = await fetchMe()
      setUser({ pid: me.pid, name: me.name, email: me.email, roles: me.roles ?? [] })
    } catch {
      setUser({ pid: res.pid, name: res.name, email: email.value.trim(), roles: [] })
    }
    toast.success(`Welcome back, ${res.name || email.value.trim()}`)
    const next = typeof route.query.next === 'string' ? route.query.next : '/doctypes'
    router.replace(next.startsWith('/') ? next : '/doctypes')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : e instanceof Error ? e.message : 'Login failed'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-canvas px-4 py-10">
    <div class="w-full max-w-[380px]">
      <div class="mb-6 flex flex-col items-center text-center">
        <span class="mb-3 flex h-11 w-11 items-center justify-center rounded-xl bg-primary text-xl font-bold text-white shadow-sm shadow-primary/30">
          r
        </span>
        <h1 class="text-[20px] font-semibold tracking-tight text-ink">rweb</h1>
        <p class="mt-0.5 text-[12.5px] text-muted">Frappe-compatible low-code on Rust</p>
      </div>

      <form
        class="rounded-xl border border-line bg-white p-6 shadow-[0_4px_16px_rgba(16,24,40,0.06)]"
        @submit.prevent="onSubmit"
      >
        <div class="mb-4">
          <label class="mb-1.5 block text-[12px] font-medium text-ink-soft" for="email">Email</label>
          <input
            id="email"
            v-model="email"
            type="email"
            autocomplete="username"
            placeholder="you@example.com"
            class="h-9 w-full rounded-md border border-field-border bg-white px-2.5 text-[13px] text-ink placeholder:text-faint outline-none transition focus:border-primary focus:ring-2 focus:ring-primary/15"
          />
        </div>
        <div class="mb-4">
          <label class="mb-1.5 block text-[12px] font-medium text-ink-soft" for="password">Password</label>
          <input
            id="password"
            v-model="password"
            type="password"
            autocomplete="current-password"
            placeholder="••••••••"
            class="h-9 w-full rounded-md border border-field-border bg-white px-2.5 text-[13px] text-ink placeholder:text-faint outline-none transition focus:border-primary focus:ring-2 focus:ring-primary/15"
          />
        </div>

        <div
          v-if="error"
          class="mb-4 flex items-start gap-2 rounded-md border border-danger-border bg-danger-bg px-3 py-2 text-[12px] text-danger"
          role="alert"
        >
          <svg class="mt-0.5 shrink-0" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
            <circle cx="12" cy="12" r="9" />
            <path d="M12 8v5M12 16h.01" />
          </svg>
          <span>{{ error }}</span>
        </div>

        <button
          type="submit"
          :disabled="loading"
          class="flex h-9 w-full items-center justify-center gap-2 rounded-md bg-primary text-[13px] font-medium text-white transition hover:bg-primary-hover active:bg-primary-active disabled:cursor-not-allowed disabled:opacity-60"
        >
          <svg v-if="loading" class="animate-spin" width="14" height="14" viewBox="0 0 24 24" fill="none">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="3" opacity="0.25" />
            <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
          </svg>
          {{ loading ? 'Signing in…' : 'Sign in' }}
        </button>
      </form>

      <p class="mt-5 text-center text-[11px] text-faint">
        rweb Desk · Frappe-compatible low-code platform on Rust
      </p>
    </div>
  </div>
</template>
