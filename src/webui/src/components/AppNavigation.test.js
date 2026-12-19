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

function linksFor(html, href) {
  const matches = [...html.matchAll(/<a\b[^>]*>/g)].map((match) => match[0])
  return matches.filter((tag) => tag.includes(`href="${href}"`))
}

describe('AppNavigation', () => {
  it('renders a floating mobile pill and rail with an active icon-label pill', async () => {
    const html = await renderAt('/settings')
    const links = [...html.matchAll(/<a\b[^>]*>/g)].map((match) => match[0])

    expect(links).toHaveLength(6)
    expect(html).toContain('aria-label="navigationLabel"')
    expect(html).toContain('fixed inset-x-3 bottom-3')
    expect(html).toContain('md:flex')
    expect(html).toContain('rounded-full')
    expect(html).toContain('bg-surface-container')
    expect(html).toContain('shadow-xl')
    expect(html).toContain('border-divider')

    const settingsLinks = linksFor(html, '/settings')
    expect(settingsLinks).toHaveLength(2)
    for (const link of settingsLinks) {
      expect(link).toContain('aria-current="page"')
      expect(link).toContain('text-primary')
      expect(link).not.toContain('text-on-surface-secondary')
    }
    expect(html.match(/bg-primary text-on-primary/g) ?? []).toHaveLength(2)
    expect(html.match(/sr-only/g) ?? []).toHaveLength(4)

    const appsLinks = linksFor(html, '/apps')
    expect(appsLinks).toHaveLength(2)
    for (const link of appsLinks) {
      expect(link).toContain('text-on-surface-secondary')
      expect(link).not.toContain('aria-current')
    }
    expect(html).not.toMatch(/[⌂▦⚙]/)
  })

  it('keeps the Apps section active on app detail routes while Home stays exact', async () => {
    const html = await renderAt('/apps/org.example.game')

    for (const link of linksFor(html, '/apps')) {
      expect(link).toContain('aria-current="page"')
      expect(link).toContain('text-primary')
    }
    for (const link of linksFor(html, '/')) {
      expect(link).toContain('text-on-surface-secondary')
      expect(link).not.toContain('aria-current')
    }
  })
})
