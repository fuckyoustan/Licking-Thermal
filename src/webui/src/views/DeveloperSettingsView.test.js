import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import DeveloperSettingsView from './DeveloperSettingsView.vue'

let pinia

beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderDeveloper() {
  const app = createSSRApp(DeveloperSettingsView)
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
      { path: '/settings/developer', component: DeveloperSettingsView },
    ],
  })
  app.use(router)
  await router.push('/settings/developer')
  await router.isReady()
  return renderToString(app)
}

describe('Developer settings view', () => {
  it('shows the developer profile and external links', async () => {
    const html = await renderDeveloper()

    expect(html).toContain('@fuckyoustan')
    expect(html).toContain('assets/shit.jpg')
    expect(html).toContain('data-external-url="https://github.com/fuckyoustan"')
    expect(html).toContain('data-external-url="tg://resolve?domain=EverythingAboutArchive"')
    expect(html).toContain('GitHub')
    expect(html).toContain('Telegram')
  })
})
