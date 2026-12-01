<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppIcon from './AppIcon.vue'
import { auth, clearToken, setUser, userInitials } from '../auth'
import { clearStore, store } from '../store'
import { paths } from '../router'
import { listDocTypes, ApiError } from '../api'
import { toast } from '../toast'

const route = useRoute()
const router = useRouter()

const doctypeQuery = ref('')
const showSearchResults = ref(false)
const collapsed = ref(window.innerWidth < 1024)
const loadingMe = ref(false)

const initials = computed(() => userInitials(auth.user?.name, auth.user?.email))
const roles = computed(() => auth.user?.roles ?? [])
const primaryRole = computed(() => roles.value.find((r) => r !== 'All') || roles.value[0] || 'Guest')

async function loadUser() {
  if (auth.user) return
  loadingMe.value = true
  try {
    // import here to avoid a circular import at module load
    const { fetchMe } = await import('../api')
    const me = await fetchMe()
    setUser({ pid: me.pid, name: me.name, email: me.email, roles: me.roles ?? [] })
  } catch (e) {
    if (e instanceof ApiError && (e.status === 401 || e.status === 0)) {
      clearToken()
      router.replace({ name: 'login' })
    }
  } finally {
    loadingMe.value = false
  }
}

function signOut() {
  clearToken()
  setUser(null)
  clearStore()
  toast.info('Signed out')
  router.replace({ name: 'login' })
}

const isDoctypesActive = computed(() => route.path.startsWith('/doctypes'))
const isDevActive = computed(() => route.path.startsWith('/dev'))

/* Global search: filters the loaded doctype list client-side, jumps to list page. */
const searchResults = computed(() => {
  const q = doctypeQuery.value.trim().toLowerCase()
  if (!q) return []
  const all = store.doctypeList ?? []
  return all
    .filter((d) => flagTable(d.istable) === false)
    .filter((d) => d.name.toLowerCase().includes(q) || (d.module ?? '').toLowerCase().includes(q))
    .slice(0, 7)
})

function flagTable(v: unknown) {
  return v === 1 || v === true || v === '1'
}

let searchTimer: number | undefined
watch(doctypeQuery, async (q) => {
  showSearchResults.value = true
  window.clearTimeout(searchTimer)
  if (!q.trim()) return
  searchTimer = window.setTimeout(async () => {
    if (store.doctypeList) return
    try {
      store.doctypeList = await listDocTypes()
    } catch {
      /* ignore — results stay empty */
    }
  }, 250)
})

function openResult(name: string) {
  showSearchResults.value = false
  doctypeQuery.value = ''
  router.push(paths.builder(name))
}

function onSearchBlur() {
  window.setTimeout(() => {
    showSearchResults.value = false
  }, 120)
}

function onSearchEnter() {
  const first = searchResults.value[0]
  if (first) openResult(first.name)
}

onMounted(async () => {
  await loadUser()
  try {
    if (!store.doctypeList) store.doctypeList = await listDocTypes()
  } catch (e) {
    /* sidebar only needs the list for topbar search; failures are silent */
  }
})
</script>

<template>
  <div class="flex min-h-screen flex-col bg-canvas">
    <!-- Top navbar: 48px -->
    <header class="sticky top-0 z-40 flex h-12 shrink-0 items-center gap-3 border-b border-line bg-white px-3">
      <button
        class="flex h-7 w-7 items-center justify-center rounded text-muted hover:bg-hover hover:text-ink lg:hidden"
        aria-label="Toggle sidebar"
        @click="collapsed = !collapsed"
      >
        <AppIcon name="menu" :size="18" />
      </button>

      <RouterLink to="/doctypes" class="flex items-center gap-2 pr-1">
        <span class="flex h-6 w-6 items-center justify-center rounded-md bg-primary text-[13px] font-bold text-white">r</span>
        <span class="text-[15px] font-semibold tracking-tight text-ink">rweb</span>
      </RouterLink>

      <div class="mx-1 hidden h-5 w-px bg-line sm:block" />

      <div class="relative w-full max-w-[420px]">
        <span class="pointer-events-none absolute left-2 top-1/2 -translate-y-1/2 text-faint">
          <AppIcon name="search" :size="14" />
        </span>
        <input
          v-model="doctypeQuery"
          placeholder="Search DocTypes…"
          class="h-7 w-full rounded-md border border-transparent bg-[#f4f5f6] pl-7 pr-2 text-[12.5px] text-ink placeholder:text-faint outline-none transition-colors hover:bg-[#eef0f2] focus:border-primary focus:bg-white focus:ring-2 focus:ring-primary/15"
          @focus="showSearchResults = true"
          @blur="onSearchBlur"
          @keydown.enter="onSearchEnter"
        />
        <div
          v-if="showSearchResults && doctypeQuery.trim()"
          class="absolute left-0 top-9 z-50 w-full overflow-hidden rounded-md border border-line bg-white py-1 shadow-lg shadow-black/5"
        >
          <button
            v-for="r in searchResults"
            :key="r.name"
            class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[12.5px] hover:bg-hover"
            @mousedown.prevent="openResult(r.name)"
          >
            <AppIcon name="doc-text" :size="13" class="text-faint" />
            <span class="text-ink">{{ r.name }}</span>
            <span class="ml-auto text-[11px] text-faint">{{ r.module }}</span>
          </button>
          <div v-if="searchResults.length === 0" class="px-3 py-2 text-[12px] text-faint">No DocTypes found</div>
        </div>
      </div>

      <div class="ml-auto flex items-center gap-3">
        <span
          v-if="roles.length"
          class="hidden items-center gap-1 rounded-full bg-primary-light px-2 py-0.5 text-[11px] font-medium text-primary sm:inline-flex"
        >
          {{ primaryRole }}
        </span>
        <div class="flex items-center gap-2">
          <span
            class="flex h-7 w-7 items-center justify-center rounded-full bg-gradient-to-br from-primary to-[#1573c8] text-[11px] font-semibold text-white"
            :title="auth.user?.email"
          >
            {{ loadingMe ? '' : initials }}
          </span>
        </div>
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <!-- Sidebar -->
      <aside
        :class="[
          'sticky top-12 hidden h-[calc(100vh-3rem)] shrink-0 flex-col border-r border-line bg-sidebar transition-[width] duration-150 md:flex',
          collapsed ? 'w-[52px]' : 'w-56',
        ]"
      >
        <nav class="flex-1 overflow-y-auto py-3">
          <p v-if="!collapsed" class="px-4 pb-1.5 pt-1 text-[10px] font-semibold uppercase tracking-[0.6px] text-faint">
            Workspaces
          </p>
          <RouterLink
            to="/doctypes"
            :class="[
              'group relative flex items-center gap-2.5 py-[7px] text-[13px] transition-colors',
              collapsed ? 'justify-center px-0' : 'px-4',
              isDoctypesActive ? 'bg-primary-light font-medium text-primary' : 'text-ink-soft hover:bg-[#ecedef] hover:text-ink',
            ]"
            :title="collapsed ? 'DocTypes' : undefined"
          >
            <span
              v-if="isDoctypesActive && !collapsed"
              class="absolute inset-y-0 left-0 w-[3px] rounded-r bg-primary"
            />
            <AppIcon name="grid" :size="15" />
            <span v-if="!collapsed">DocTypes</span>
          </RouterLink>
          <div
            :class="[
              'flex items-center gap-2.5 py-[7px] text-[13px] text-faint',
              collapsed ? 'justify-center px-0' : 'px-4',
            ]"
            title="Sites (coming soon)"
            aria-disabled="true"
          >
            <AppIcon name="server" :size="15" />
            <span v-if="!collapsed">Sites</span>
            <span v-if="!collapsed" class="ml-auto rounded bg-line-soft px-1 text-[9px] font-semibold uppercase text-faint">soon</span>
          </div>
          <RouterLink
            to="/dev"
            :class="[
              'group relative flex items-center gap-2.5 py-[7px] text-[13px] transition-colors',
              collapsed ? 'justify-center px-0' : 'px-4',
              isDevActive ? 'bg-primary-light font-medium text-primary' : 'text-ink-soft hover:bg-[#ecedef] hover:text-ink',
            ]"
            :title="collapsed ? 'Dev processes' : undefined"
          >
            <span v-if="isDevActive && !collapsed" class="absolute inset-y-0 left-0 w-[3px] rounded-r bg-primary" />
            <AppIcon name="sliders" :size="15" />
            <span v-if="!collapsed">Dev</span>
          </RouterLink>
        </nav>

        <!-- User card -->
        <div class="border-t border-line p-2.5">
          <div :class="collapsed ? 'flex justify-center' : 'flex items-center gap-2'">
            <span
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-primary to-[#1573c8] text-[11px] font-semibold text-white"
            >
              {{ initials }}
            </span>
            <div v-if="!collapsed" class="min-w-0 flex-1">
              <p class="truncate text-[12px] font-medium text-ink" :title="auth.user?.email">{{ auth.user?.email || auth.user?.name || 'Loading…' }}</p>
              <p class="truncate text-[10.5px] text-faint" :title="roles.join(', ')">
                {{ roles.length ? roles.join(', ') : '—' }}
              </p>
            </div>
            <button
              v-if="!collapsed"
              class="shrink-0 rounded p-1 text-muted hover:bg-hover hover:text-danger"
              title="Sign out"
              aria-label="Sign out"
              @click="signOut"
            >
              <AppIcon name="logout" :size="14" />
            </button>
          </div>
          <button
            v-if="collapsed"
            class="mt-2 flex w-full justify-center rounded p-1 text-muted hover:bg-hover hover:text-danger"
            title="Sign out"
            @click="signOut"
          >
            <AppIcon name="logout" :size="14" />
          </button>
        </div>
      </aside>

      <!-- Main -->
      <main class="min-w-0 flex-1">
        <RouterView />
      </main>
    </div>
  </div>
</template>
