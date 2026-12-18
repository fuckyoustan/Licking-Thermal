import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'
import SettingsView from './SettingsView.vue'

vi.mock('../services/ksuBridge.js', () => ({
  exec: vi.fn(),
  fullScreen: vi.fn(),
  toast: vi.fn(),
}))
vi.mock('../services/bannerRepository.js', () => ({
  loadCustomBanner: vi.fn(),
  resetCustomBanner: vi.fn(),
  saveCustomBanner: vi.fn(),
}))
vi.mock('../i18n/index.js', () => ({
  i18n: { global: { locale: { value: 'en' }, t: (key) => key } },
  loadLocale: vi.fn(),
  supportedLanguages: ['en', 'id', 'ja', 'jv'],
}))

let pinia

beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderSettings() {
  const app = createSSRApp(SettingsView)
  app.use(pinia)
  app.use(
    createI18n({
      legacy: false,
      locale: 'en',
      messages: { en: {} },
      missingWarn: false,
      fallbackWarn: false,
    }),
  )
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/settings', component: SettingsView },
      { path: '/:pathMatch(.*)*', component: { template: '<div />' } },
    ],
  })
  await router.push('/settings')
  await router.isReady()
  app.use(router)
  return renderToString(app)
}

describe('Settings view', () => {
  it('renders the settings hub with links to every section', async () => {
    const preferences = usePreferencesStore()
    const thermal = useThermalStore()
    preferences.language = 'en'
    thermal.loading = false

    const html = await renderSettings()

    expect(html).toContain('href="/settings/thermal"')
    expect(html).toContain('href="/settings/mode-zone"')
    expect(html).toContain('href="/settings/appearance"')
    expect(html).toContain('href="/settings/language"')
    expect(html).toContain('href="/settings/developer"')
    expect(html).toContain('data-action="save-log"')
    expect(html).toContain('md3-list')
    expect(html).toContain('bg-primary-container')
    expect(html).toContain('asSectionPref')
    expect(html).toContain('settingsSectionOthers')
  })

  it('keeps the old inline settings controls off the hub', async () => {
    const html = await renderSettings()

    expect(html).not.toContain('data-setting="monet"')
    expect(html).not.toContain('data-setting="blur"')
    expect(html).not.toContain('data-setting="fullscreen"')
  })
})
