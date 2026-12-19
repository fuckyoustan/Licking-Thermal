import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import en from '../../public/assets/lang/en.json'
import { useAppsStore } from '../stores/apps.js'
import AppsView from './AppsView.vue'

let pinia
beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderApps() {
  const app = createSSRApp(AppsView)
  app.use(pinia)
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en }, missingWarn: false, fallbackWarn: false }))
  app.use(createRouter({ history: createMemoryHistory(), routes: [
    { path: '/apps', name: 'Apps', component: AppsView },
    { path: '/apps/:packageName', name: 'AppSettings', component: AppsView },
  ] }))
  return renderToString(app)
}

describe('Apps view', () => {
  it('renders searchable app rows with icon, package, enabled state and a detail route', async () => {
    const store = useAppsStore()
    store.loading = false
    store.apps = [
      { packageName: 'org.example.enabled', appLabel: 'Enabled Game', icon: 'ksu://icon/org.example.enabled' },
      { packageName: 'org.example.other', appLabel: 'Other App', icon: null },
    ]
    store.activePackages = ['org.example.enabled']

    const html = await renderApps()

    expect(html).toContain('placeholder="Search apps..."')
    expect(html).toContain('Enabled Game')
    expect(html).toContain('org.example.enabled')
    expect(html).toContain('ksu://icon/org.example.enabled')
    expect(html).toContain('data-enabled="true"')
    expect(html).toContain('href="/apps/org.example.enabled"')
    expect(html).toContain('data-enabled="false"')
    expect(html).toContain('bg-surface-container')
    expect(html).toContain('rounded-[20px]')
    expect(html).toContain('divide-divider')
    expect(html).toContain('h-11 w-11')
    expect(html).toContain('rounded-[14px]')
    expect(html).toContain('bg-primary/10')
    expect(html.match(/>Enabled</g) || []).toHaveLength(1)
  })

  it('shows loading, empty and clear-search states', async () => {
    const store = useAppsStore()
    store.loading = true
    const loading = await renderApps()
    expect(loading).toContain('Looking for apps...')

    store.loading = false
    store.searchQuery = 'missing'
    const empty = await renderApps()
    expect(empty).toContain('No apps found.')
    expect(empty).toContain('aria-label="Clear search"')
  })
})
