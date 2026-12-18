import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { usePreferencesStore } from '../stores/preferences.js'
import LanguageSettingsView from './LanguageSettingsView.vue'

let pinia

beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderLanguage(setup) {
  const preferences = usePreferencesStore()
  preferences.language = 'en'
  setup?.(preferences)

  const app = createSSRApp(LanguageSettingsView)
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
      { path: '/settings/language', component: LanguageSettingsView },
    ],
  })
  app.use(router)
  await router.push('/settings/language')
  await router.isReady()
  return renderToString(app)
}

describe('Language settings view', () => {
  it('lists only the four supported languages and marks the active one', async () => {
    const html = await renderLanguage((preferences) => {
      preferences.language = 'ja'
    })

    expect(html).toContain('English')
    expect(html).toContain('Bahasa Indonesia')
    expect(html).toContain('日本語')
    expect(html).toContain('Basa Jawa')
    expect((html.match(/type="radio"/g) || []).length).toBe(4)
    expect(html).toMatch(/value="ja"[^>]*checked/)
    expect(html).not.toContain('value="system"')
  })
})
