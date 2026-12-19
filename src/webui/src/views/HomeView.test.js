import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useThermalStore } from '../stores/thermal.js'
import HomeView from './HomeView.vue'

vi.mock('../services/ksuBridge.js', () => ({ exec: vi.fn(), fullScreen: vi.fn(), toast: vi.fn() }))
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

async function renderHome() {
  const app = createSSRApp(HomeView)
  app.use(pinia)
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en: {} }, missingWarn: false, fallbackWarn: false }))
  app.use(createRouter({ history: createMemoryHistory(), routes: [] }))
  return renderToString(app)
}

describe('Home view', () => {
  it('shows a status hero, grouped device info and actions without the banner', async () => {
    const thermal = useThermalStore()
    thermal.loading = false
    thermal.status = 'Horny'
    thermal.pid = '4242'
    thermal.deviceInfo = { version: '2.1', model: 'Device', android: '15', chipset: 'board', kernel: 'kernel' }
    const html = await renderHome()

    expect(html).toContain('data-home-status="Horny"')
    expect(html).toContain('data-status-hero="active"')
    expect(html).toContain('statusActive')
    expect(html).toContain('data-info-group="device"')
    expect(html).toContain('data-info-group="system"')
    expect(html).toContain('PID: 4242')
    expect(html).toContain('2.1')
    expect(html).toContain('Device')
    expect(html).toContain('data-info="version"')
    expect(html).toContain('data-info="kernel"')
    expect(html).not.toContain('assets/shit.jpg')
    expect(html).not.toContain('banner.jpg')
    expect(html).toContain('data-action="save-log"')
    expect(html).toContain('https://t.me/EverythingAboutArchive/221')
  })

  it('renders balanced service state with secondary status text', async () => {
    const thermal = useThermalStore()
    thermal.loading = false
    thermal.status = 'NotHorny'
    thermal.pid = null

    const html = await renderHome()

    expect(html).toContain('data-home-status="NotHorny"')
    expect(html).toContain('PID: NULL')
    expect(html).toContain('data-status-hero="balanced"')
    expect(html).toContain('statusBalanced')
  })
})
