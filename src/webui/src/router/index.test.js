import { describe, expect, it } from 'vitest'
import { createMemoryHistory } from 'vue-router'
import { createAppRouter } from './index.js'

describe('application routes', () => {
  it('resolves all top-level and app-detail paths', () => {
    const router = createAppRouter(createMemoryHistory())

    expect(router.resolve('/').matched).toHaveLength(1)
    expect(router.resolve('/apps').matched).toHaveLength(1)
    expect(router.resolve('/settings').matched).toHaveLength(1)
    expect(router.resolve('/apps/com.example.game').params.packageName).toBe('com.example.game')
  })

  it('redirects unknown paths to Home', async () => {
    const router = createAppRouter(createMemoryHistory())

    await router.push('/missing')

    expect(router.currentRoute.value.path).toBe('/')
  })
})
