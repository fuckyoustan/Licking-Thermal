import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { usePreferencesStore } from './preferences.js'
import { createPinia, setActivePinia } from 'pinia'
import { fullScreen, toast } from '../services/ksuBridge.js'
import { loadCustomBanner, resetCustomBanner, saveCustomBanner } from '../services/bannerRepository.js'

vi.mock('../services/ksuBridge.js', () => ({
  fullScreen: vi.fn(),
  toast: vi.fn(),
}))

vi.mock('../services/bannerRepository.js', () => ({
  loadCustomBanner: vi.fn(),
  resetCustomBanner: vi.fn(),
  saveCustomBanner: vi.fn(),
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
  it('loads existing locale, Monet, blur, fullscreen, and custom banner preferences', async () => {
    vi.stubGlobal('localStorage', createStorage({
      licking_lang: 'ja',
      licking_monet: '1',
      licking_blur: 'progressive',
      licking_fullscreen: '1',
      licking_banner_custom: '1',
      licking_banner_data: 'data:image/png;base64,AA==',
    }))
    vi.mocked(fullScreen).mockReturnValue(true)
    vi.stubGlobal('ksu', { fullScreen: vi.fn() })
    const store = usePreferencesStore()

    await store.load()

    expect(store.language).toBe('ja')
    expect(store.monetEnabled).toBe(true)
    expect(store.blurMode).toBe('progressive')
    expect(store.fullscreen).toBe(true)
    expect(store.bannerSrc).toBe('data:image/png;base64,AA==')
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

  it('loads the module banner before using localStorage and reflects persisted uploads', async () => {
    vi.mocked(loadCustomBanner).mockResolvedValue({ src: './banner_custom.webp', isCustom: true })
    const store = usePreferencesStore()

    await store.load()

    expect(store.bannerSrc).toBe('./banner_custom.webp')
    expect(store.bannerIsCustom).toBe(true)
    vi.mocked(saveCustomBanner).mockResolvedValue({ persisted: true, src: './banner_custom.webp?t=1' })

    await store.saveBanner({ name: 'banner.webp', type: 'image/webp', size: 12 })

    expect(store.bannerSrc).toBe('./banner_custom.webp?t=1')
    expect(store.bannerIsCustom).toBe(true)
    expect(toast).toHaveBeenCalledWith('bannerSaved')
  })

  it('keeps an in-memory fallback when banner persistence fails and resets both copies', async () => {
    const dataUrl = 'data:image/png;base64,AA=='
    vi.mocked(saveCustomBanner).mockResolvedValue({ persisted: false, src: dataUrl, error: 'bannerSaveFailed' })
    vi.mocked(resetCustomBanner).mockResolvedValue({ src: './assets/banner.jpg', isCustom: false })
    const store = usePreferencesStore()

    await store.saveBanner({ name: 'banner.png', type: 'image/png', size: 2 })

    expect(store.bannerSrc).toBe(dataUrl)
    expect(store.bannerIsCustom).toBe(true)
    expect(toast).toHaveBeenCalledWith('bannerSaveFailed')

    await store.resetBanner()

    expect(store.bannerSrc).toBe('./assets/banner.jpg')
    expect(store.bannerIsCustom).toBe(false)
    expect(resetCustomBanner).toHaveBeenCalledOnce()
  })
})
