import { describe, expect, it } from 'vitest'
import { createMemoryHistory } from 'vue-router'
import { createAppRouter } from './index.js'

describe('application routes', () => {
  it('resolves all top-level and app-detail paths', () => {
    const router = createAppRouter(createMemoryHistory())

    expect(router.resolve('/').matched).toHaveLength(1)
    expect(router.resolve('/apps').matched).toHaveLength(1)
    expect(router.resolve('/settings').matched).toHaveLength(1)
    expect(router.resolve('/settings/thermal').name).toBe('ThermalSettings')
    expect(router.resolve('/settings/mode-zone').name).toBe('ModeZoneSettings')
    expect(router.resolve('/settings/appearance').name).toBe('AppearanceSettings')
    expect(router.resolve('/settings/language').name).toBe('LanguageSettings')
    expect(router.resolve('/settings/developer').name).toBe('DeveloperSettings')
    expect(router.resolve('/apps/com.example.game').params.packageName).toBe('com.example.game')
  })

  it('exposes named routes for top-level pages and app detail', () => {
    const router = createAppRouter(createMemoryHistory())

    expect(router.resolve('/').name).toBe('Home')
    expect(router.resolve('/apps').name).toBe('Apps')
    expect(router.resolve('/settings').name).toBe('Settings')
    expect(router.resolve('/apps/com.example.game').name).toBe('AppSettings')
  })

  it('redirects unknown paths to Home', async () => {
    const router = createAppRouter(createMemoryHistory())

    await router.push('/missing')

    expect(router.currentRoute.value.path).toBe('/')
  })
})
