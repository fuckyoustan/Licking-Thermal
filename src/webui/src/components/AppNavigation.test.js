import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it } from 'vitest'
import AppNavigation from './AppNavigation.vue'

async function renderAt(path) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
  await router.push(path)
  await router.isReady()

  const i18n = createI18n({
    legacy: false,
    locale: 'en',
    messages: {
      en: {
        navigationLabel: 'navigationLabel',
        navHome: 'navHome',
        navApps: 'navApps',
        navSettings: 'navSettings',
      },
    },
  })
  const app = createSSRApp(AppNavigation)
  app.use(router)
  app.use(i18n)
  return renderToString(app)
}

describe('AppNavigation', () => {
  it('renders three labeled icon links with the active section highlighted', async () => {
    const html = await renderAt('/settings/thermal')
    const links = html.match(/<a\b[^>]*class="[^"]*footer-btn[^"]*"[^>]*>/g) ?? []

    expect(links).toHaveLength(3)
    expect(html).toContain('aria-label="navigationLabel"')

    const settingsLink = links.find((tag) => tag.includes('href="/settings"'))
    expect(settingsLink).toContain('text-on-background')
    expect(settingsLink).toContain('aria-current="page"')
    expect(settingsLink).not.toContain('text-on-surface-variant')

    const appsLink = links.find((tag) => tag.includes('href="/apps"'))
    expect(appsLink).toContain('text-on-surface-variant')
    expect(appsLink).not.toContain('aria-current')

    expect(html).toContain('bg-surface-container')
    expect(html).not.toMatch(/[⌂▦⚙]/)
  })
})
