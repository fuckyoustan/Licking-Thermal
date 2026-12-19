import { createSSRApp, h } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it } from 'vitest'
import TopAppBar from './TopAppBar.vue'

async function renderBar(props = {}, slots = {}) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
  await router.push('/apps/com.example.game')
  await router.isReady()

  const i18n = createI18n({
    legacy: false,
    locale: 'en',
    messages: { en: { back: 'Back' } },
  })
  const app = createSSRApp({
    render: () => h(TopAppBar, props, slots),
  })
  app.use(router)
  app.use(i18n)
  return renderToString(app)
}

describe('TopAppBar', () => {
  it('renders a large MIUIX title with actions slot', async () => {
    const html = await renderBar(
      { title: 'Settings', large: true },
      { actions: () => h('button', { 'aria-label': 'More' }, '…') },
    )

    expect(html).toContain('<header')
    expect(html).toContain('sticky top-0')
    expect(html).toContain('text-title1')
    expect(html).toContain('Settings')
    expect(html).toContain('aria-label="More"')
    expect(html).not.toContain('href="/apps"')
  })

  it('renders a compact bar with a back link', async () => {
    const html = await renderBar({ title: 'Game settings', backTo: '/apps' })

    expect(html).toContain('text-title3')
    expect(html).toContain('Game settings')
    expect(html).toContain('href="/apps"')
    expect(html).toContain('aria-label="Back"')
    expect(html).not.toContain('--window-inset-top')
  })
})
