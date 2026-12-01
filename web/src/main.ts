import { createApp } from 'vue'
import { setConfig } from 'frappe-ui'
import App from './App.vue'
import { router } from './router'
import { getToken } from './auth'
import './style.css'

// frappe-ui's data composables (useList/useDoc/useCall) hit our Frappe-compatible
// endpoints. Inject the Desk JWT on every request so they work unauthenticated-free.
const authHeaders = (): Record<string, string> => {
  const token = getToken()
  return token ? { Authorization: `Bearer ${token}` } : {}
}
setConfig('requestHeaders', authHeaders)

createApp(App).use(router).mount('#app')
