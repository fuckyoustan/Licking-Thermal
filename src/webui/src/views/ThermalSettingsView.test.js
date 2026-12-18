import { describe, expect, it, beforeEach } from 'vitest'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import en from '../../public/assets/lang/en.json'
import id from '../../public/assets/lang/id.json'
import ja from '../../public/assets/lang/ja.json'
import jv from '../../public/assets/lang/jv.json'
import { useThermalStore } from '../stores/thermal.js'
import ThermalSettingsView from './ThermalSettingsView.vue'

async function renderThermal(setup) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const thermal = useThermalStore()
  setup?.(thermal)
  const app = createSSRApp(ThermalSettingsView)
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
  app.use(createRouter({ history: createMemoryHistory(), routes: [] }))
  return renderToString(app)
}

describe('Thermal settings view', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('provides translated labels for every mode and thermal-zone option', () => {
    for (const catalog of [en, id, ja, jv]) {
      expect(catalog.modeAutomatic).toBeTruthy()
      expect(catalog.modeStatic).toBeTruthy()
      expect(catalog.zoneKill).toBeTruthy()
      expect(catalog.zoneSpoof).toBeTruthy()
    }
  })

  it('shows disable HAL only with aggressive mode and fast charge only in automatic mode', async () => {
    const hidden = await renderThermal((thermal) => {
      thermal.hal = false
      thermal.mode = 'automatic'
      thermal.fastChargeSupported = true
      thermal.zone = '1'
    })

    expect(hidden).not.toContain('data-setting="disable-hal"')
    expect(hidden).toContain('data-setting="fast-charge"')
    expect(hidden).toContain('data-setting="aggressive"')
    expect(hidden).toContain('data-setting="disable-panic"')

    const shown = await renderThermal((thermal) => {
      thermal.hal = true
      thermal.mode = 'static'
      thermal.fastChargeSupported = true
      thermal.zone = '1'
    })

    expect(shown).toContain('data-setting="disable-hal"')
    expect(shown).not.toContain('data-setting="fast-charge"')
  })
})
