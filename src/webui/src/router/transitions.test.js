import { describe, expect, it } from 'vitest'
import { getPageTransition } from './transitions.js'

describe('page transitions', () => {
  it('does not animate swaps between top-level pages', () => {
    expect(getPageTransition('/', '/apps')).toBe('')
    expect(getPageTransition('/apps', '/settings')).toBe('')
    expect(getPageTransition('/settings', '/')).toBe('')
  })

  it('opens children and closes back to parent', () => {
    expect(getPageTransition('/apps', '/apps/com.example')).toBe('page-open')
    expect(getPageTransition('/settings', '/settings/thermal')).toBe('page-open')
    expect(getPageTransition('/settings/thermal', '/settings')).toBe('page-close')
    expect(getPageTransition('/apps/com.example', '/apps')).toBe('page-close')
    expect(getPageTransition('/settings/thermal', '/settings/appearance')).toBe('')
  })

  it('treats root as parent for deeper paths', () => {
    expect(getPageTransition('/', '/settings/thermal')).toBe('page-open')
    expect(getPageTransition('/settings/thermal', '/')).toBe('page-close')
  })
})
