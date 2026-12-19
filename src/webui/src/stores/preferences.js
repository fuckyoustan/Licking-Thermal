import { defineStore } from 'pinia'
import { fullScreen, toast } from '../services/ksuBridge.js'
import { i18n, loadLocale, supportedLanguages } from '../i18n/index.js'

function readStorage(key) {
  try {
    return globalThis.localStorage?.getItem(key) ?? null
  } catch {
    return null
  }
}

function writeStorage(key, value) {
  try {
    globalThis.localStorage?.setItem(key, value)
  } catch {
    // Preferences remain usable for the current session when storage is unavailable.
  }
}

function removeStorage(key) {
  try {
    globalThis.localStorage?.removeItem(key)
  } catch {
    // Ignore unavailable storage.
  }
}

function applyMonet(enabled) {
  globalThis.document?.documentElement?.setAttribute('data-monet', enabled ? 'on' : 'off')
}

function applyBlur(mode) {
  const body = globalThis.document?.body
  if (!body) return
  body.classList.toggle('blur-on', mode !== 'off')
  body.classList.toggle('blur-gaussian', mode === 'gaussian')
  body.classList.toggle('blur-progressive', mode === 'progressive')
}

export const usePreferencesStore = defineStore('preferences', {
  state: () => ({
    language: 'en',
    monetEnabled: false,
    blurMode: 'off',
    fullscreen: false,
  }),
  actions: {
    async load() {
      const savedLanguage = readStorage('licking_lang')
      this.language = supportedLanguages.includes(savedLanguage) ? savedLanguage : 'en'
      this.monetEnabled = readStorage('licking_monet') === '1'
      const savedBlur = readStorage('licking_blur')
      this.blurMode = savedBlur === 'gaussian' || savedBlur === 'progressive' ? savedBlur : 'off'
      applyMonet(this.monetEnabled)
      applyBlur(this.blurMode)

      const fullscreenSaved = readStorage('licking_fullscreen') === '1'
      if (fullscreenSaved) await this.setFullscreen(true, false)
      else this.fullscreen = false
      await loadLocale(this.language)
    },

    async setLanguage(language) {
      const selected = supportedLanguages.includes(language) ? language : 'en'
      await loadLocale(selected)
      this.language = selected
      writeStorage('licking_lang', selected)
    },

    setMonetEnabled(enabled) {
      this.monetEnabled = Boolean(enabled)
      writeStorage('licking_monet', this.monetEnabled ? '1' : '0')
      applyMonet(this.monetEnabled)
    },

    setBlurMode(mode) {
      this.blurMode = ['off', 'gaussian', 'progressive'].includes(mode) ? mode : 'off'
      writeStorage('licking_blur', this.blurMode)
      applyBlur(this.blurMode)
    },

    async setFullscreen(enabled, showUnsupportedToast = true) {
      const requested = Boolean(enabled)
      try {
        if (typeof globalThis.ksu?.fullScreen !== 'function') throw new Error('unsupported')
        fullScreen(requested)
        this.fullscreen = requested
        writeStorage('licking_fullscreen', requested ? '1' : '0')
        return true
      } catch {
        this.fullscreen = false
        removeStorage('licking_fullscreen')
        if (showUnsupportedToast) toast(i18n.global.t('toastFullscreenUnsupported'))
        return false
      }
    },

  },
})
