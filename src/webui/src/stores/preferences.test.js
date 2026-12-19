import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { usePreferencesStore } from './preferences.js'
import { createPinia, setActivePinia } from 'pinia'
import { fullScreen, toast } from '../services/ksuBridge.js'

vi.mock('../services/ksuBridge.js', () => ({
  fullScreen: vi.fn(),
  toast: vi.fn(),
}))

vi.mock('../i18n/index.js', () => ({
  i18n: { global: { locale: { value: 'en' }, t: (key) => key } },
  loadLocale: vi.fn(async () => {}),
  supportedLanguages: ['en', 'id', 'ja', 'jv'],
}))

function createStorage(initial = {}) {
  const values = new Map(Object.entries(initial))
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => values.set(key, String(value)),
    removeItem: (key) => values.delete(key),
  }
}

beforeEach(() => {
  setActivePinia(createPinia())
  vi.clearAllMocks()
  vi.stubGlobal('localStorage', createStorage())
  vi.stubGlobal('document', {
    documentElement: { setAttribute: vi.fn() },
    body: { classList: { add: vi.fn(), remove: vi.fn(), toggle: vi.fn() } },
  })
})

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('preferences store', () => {
  it('loads existing locale, Monet, blur and fullscreen preferences', async () => {
    vi.stubGlobal('localStorage', createStorage({
      licking_lang: 'ja',
      licking_monet: '1',
      licking_blur: 'progressive',
      licking_fullscreen: '1',
    }))
    vi.mocked(fullScreen).mockReturnValue(true)
    vi.stubGlobal('ksu', { fullScreen: vi.fn() })
    const store = usePreferencesStore()

    await store.load()

    expect(store.language).toBe('ja')
    expect(store.monetEnabled).toBe(true)
    expect(store.blurMode).toBe('progressive')
    expect(store.fullscreen).toBe(true)
    expect(document.documentElement.setAttribute).toHaveBeenCalledWith('data-monet', 'on')
  })

  it('defaults blur to off and resets unsupported fullscreen without persisting success', async () => {
    vi.mocked(fullScreen).mockReturnValue(false)
    const store = usePreferencesStore()

    await store.load()

    expect(store.blurMode).toBe('off')
    expect(store.fullscreen).toBe(false)
    await expect(store.setFullscreen(true)).resolves.toBe(false)
    expect(store.fullscreen).toBe(false)
    expect(localStorage.getItem('licking_fullscreen')).toBeNull()
    expect(toast).toHaveBeenCalledOnce()
  })

  it('persists locale and blur under the existing localStorage keys', async () => {
    const store = usePreferencesStore()

    await store.setLanguage('id')
    store.setBlurMode('gaussian')

    expect(localStorage.getItem('licking_lang')).toBe('id')
    expect(localStorage.getItem('licking_blur')).toBe('gaussian')
  })

})
