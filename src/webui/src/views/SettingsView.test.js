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
  it('renders every preference group inline on a single MIUIX page', async () => {
    const preferences = usePreferencesStore()
    const thermal = useThermalStore()
    preferences.language = 'en'
    thermal.loading = false

    const html = await renderSettings()

    for (const setting of [
      'aggressive',
      'disable-panic',
      'operation-mode',
      'thermal-zone',
      'appearance',
      'monet',
      'blur',
      'fullscreen',
      'language',
      'developer',
    ]) {
      expect(html).toContain(`data-setting="${setting}"`)
    }

    expect(html).not.toContain('href="/settings/')
    expect(html).toContain('data-setting="language"')
    expect(html).toContain('value="en" checked')
    expect(html).toContain('value="id"')
    expect(html).toContain('value="ja"')
    expect(html).toContain('value="jv"')
    expect(html).toContain('Bahasa Indonesia')
    expect(html).toContain('日本語')
    expect(html).toContain('Basa Jawa')

    expect(html).toContain('thermalConfig')
    expect(html).toContain('settingsSectionOthers')
    expect(html).toContain('data-action="save-log"')
    expect(html).toContain('data-external-url="https://t.me/EverythingAboutArchive/221"')
    expect(html).toContain('data-external-url="https://github.com/fuckyoustan"')
    expect(html).toContain('data-external-url="tg://resolve?domain=EverythingAboutArchive"')
    expect(html).toContain('@fuckyoustan')
    expect(html).toContain('rounded-[20px]')

    // Conditional rows stay hidden with default state.
    expect(html).not.toContain('data-setting="disable-hal"')
    expect(html).not.toContain('data-setting="fast-charge"')
    expect(html).not.toContain('data-setting="thermal-policy"')
    expect(html).not.toContain('data-setting="blur-mode"')
  })

  it('reveals conditional thermal, policy and blur controls from store state', async () => {
    const preferences = usePreferencesStore()
    const thermal = useThermalStore()
    thermal.loading = false
    thermal.hal = true
    thermal.mode = 'automatic'
    thermal.fastChargeSupported = true
    thermal.zone = '0'
    thermal.policyOptions = ['stepwise', 'userspace']
    thermal.currentPolicy = 'stepwise'
    preferences.blurMode = 'gaussian'

    const html = await renderSettings()

    expect(html).toContain('data-setting="disable-hal"')
    expect(html).toContain('data-setting="fast-charge"')
    expect(html).toContain('data-setting="thermal-policy"')
    expect(html).toContain('data-setting="blur-mode"')
    expect(html).toContain('value="gaussian" checked')
    expect(html).toContain('value="userspace"')
    expect(html).toContain('value="stepwise" checked')
    expect(html).not.toContain('setBannerChange')
    expect(html).not.toContain('setBannerReset')
  })

  it('hides fast charge outside automatic mode', async () => {
    const thermal = useThermalStore()
    thermal.loading = false
    thermal.hal = true
    thermal.mode = 'static'
    thermal.fastChargeSupported = true

    const html = await renderSettings()

    expect(html).toContain('data-setting="disable-hal"')
    expect(html).not.toContain('data-setting="fast-charge"')
  })
})
