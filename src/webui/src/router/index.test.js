import { describe, expect, it } from 'vitest'
import { createMemoryHistory } from 'vue-router'
import { createAppRouter } from './index.js'

describe('application routes', () => {
  it('resolves the top-level pages and app detail route', () => {
    const router = createAppRouter(createMemoryHistory())

    expect(router.resolve('/').matched).toHaveLength(1)
    expect(router.resolve('/apps').matched).toHaveLength(1)
    expect(router.resolve('/settings').matched).toHaveLength(1)
    expect(router.resolve('/apps/com.example.game').name).toBe('AppSettings')
    expect(router.resolve('/apps/com.example.game').params.packageName).toBe('com.example.game')
  })

  it('exposes named routes for top-level pages and app detail', () => {
    const router = createAppRouter(createMemoryHistory())

    expect(router.resolve('/').name).toBe('Home')
    expect(router.resolve('/apps').name).toBe('Apps')
    expect(router.resolve('/settings').name).toBe('Settings')
    expect(router.resolve('/apps/com.example.game').name).toBe('AppSettings')
  })

  it('redirects unknown paths and removed settings subroutes to Home', async () => {
    const router = createAppRouter(createMemoryHistory())

    await router.push('/missing')
    expect(router.currentRoute.value.path).toBe('/')

    await router.push('/settings/thermal')
    expect(router.currentRoute.value.path).toBe('/')

    await router.push('/settings/appearance')
    expect(router.currentRoute.value.path).toBe('/')
  })
})
