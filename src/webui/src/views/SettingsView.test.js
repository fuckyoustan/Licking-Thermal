import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import en from '../../public/assets/lang/en.json'
import id from '../../public/assets/lang/id.json'
import ja from '../../public/assets/lang/ja.json'
import jv from '../../public/assets/lang/jv.json'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'
import SettingsView from './SettingsView.vue'

vi.mock('../services/ksuBridge.js', () => ({ exec: vi.fn(), fullScreen: vi.fn(), toast: vi.fn() }))
vi.mock('../services/bannerRepository.js', () => ({ loadCustomBanner: vi.fn(), resetCustomBanner: vi.fn(), saveCustomBanner: vi.fn() }))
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
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en: {} }, missingWarn: false, fallbackWarn: false }))
  app.use(createRouter({ history: createMemoryHistory(), routes: [] }))
  return renderToString(app)
}

describe('Settings view', () => {
  it('provides translated labels for every mode and thermal-zone option', () => {
    for (const catalog of [en, id, ja, jv]) {
      expect(catalog.modeAutomatic).toBeTruthy()
      expect(catalog.modeStatic).toBeTruthy()
      expect(catalog.zoneKill).toBeTruthy()
      expect(catalog.zoneSpoof).toBeTruthy()
    }
  })

  it('shows HAL, charge, and thermal policy rows only when their legacy conditions are met', async () => {
    const thermal = useThermalStore()
    thermal.hal = false
    thermal.mode = 'automatic'
    thermal.fastChargeSupported = true
    thermal.zone = '1'
    const preferences = usePreferencesStore()
    preferences.language = 'en'

    const hidden = await renderSettings()
    expect(hidden).not.toContain('data-setting="disable-hal"')
    expect(hidden).not.toContain('data-setting="thermal-policy"')
    expect(hidden).toContain('data-setting="fast-charge"')

    thermal.hal = true
    thermal.zone = '0'
    const shown = await renderSettings()
    expect(shown).toContain('data-setting="disable-hal"')
    expect(shown).toContain('data-setting="thermal-policy"')
  })
})
