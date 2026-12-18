import { describe, expect, it, beforeEach } from 'vitest'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { useThermalStore } from '../stores/thermal.js'
import ModeZoneSettingsView from './ModeZoneSettingsView.vue'

async function renderModeZone(setup) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const thermal = useThermalStore()
  setup?.(thermal)
  const app = createSSRApp(ModeZoneSettingsView)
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

describe('Mode and zone settings view', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('shows mode and zone options and hides policy for the kill zone', async () => {
    const html = await renderModeZone((thermal) => {
      thermal.zone = '1'
      thermal.mode = 'automatic'
      thermal.policyOptions = ['stepwise', 'userspace']
    })

    expect(html).toContain('modeAutomatic')
    expect(html).toContain('modeStatic')
    expect(html).toContain('zoneKill')
    expect(html).toContain('zoneSpoof')
    expect(html).not.toContain('data-setting="thermal-policy"')
  })

  it('shows policy options when the zone is spoofed', async () => {
    const html = await renderModeZone((thermal) => {
      thermal.zone = '0'
      thermal.currentPolicy = 'userspace'
      thermal.policyOptions = ['stepwise', 'userspace']
    })

    expect(html).toContain('data-setting="thermal-policy"')
    expect(html).toContain('stepwise')
    expect(html).toContain('userspace')
  })
})
