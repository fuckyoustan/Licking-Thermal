import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { usePreferencesStore } from '../stores/preferences.js'
import AppearanceSettingsView from './AppearanceSettingsView.vue'

let pinia

beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderAppearance(setup) {
  const preferences = usePreferencesStore()
  preferences.language = 'en'
  preferences.monetEnabled = false
  preferences.blurMode = 'off'
  preferences.fullscreen = false
  preferences.bannerSrc = './assets/banner.jpg'
  preferences.bannerIsCustom = false
  setup?.(preferences)

  const app = createSSRApp(AppearanceSettingsView)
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
      { path: '/settings', component: { template: '<div />' } },
      { path: '/settings/appearance', component: AppearanceSettingsView },
    ],
  })
  app.use(router)
  await router.push('/settings/appearance')
  await router.isReady()
  return renderToString(app)
}

describe('Appearance settings view', () => {
  it('shows banner, appearance, and display controls', async () => {
    const html = await renderAppearance()

    expect(html).toContain('data-setting="monet"')
    expect(html).toContain('data-setting="blur"')
    expect(html).toContain('data-setting="fullscreen"')
    expect(html).not.toContain('data-setting="blur-mode"')
    expect(html).toContain('setBannerFormats')
    expect(html).not.toContain('setBannerReset')
    expect(html).toContain('src="./assets/banner.jpg"')
  })

  it('shows blur mode choices and the reset action for a custom banner', async () => {
    const html = await renderAppearance((preferences) => {
      preferences.blurMode = 'gaussian'
      preferences.bannerIsCustom = true
    })

    expect(html).toContain('data-setting="blur-mode"')
    expect(html).toContain('blurGaussian')
    expect(html).toContain('blurProgressive')
    expect(html).toContain('setBannerReset')
    expect(html).toContain('value="gaussian"')
    expect(html).toContain('value="progressive"')
  })
})
