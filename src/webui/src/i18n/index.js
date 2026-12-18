import { createI18n } from 'vue-i18n'

export const supportedLanguages = ['en', 'id', 'ja', 'jv']

export const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: 'en',
  messages: {},
})

const loaded = new Set()

export async function loadLocale(locale, fetcher = globalThis.fetch) {
  const language = supportedLanguages.includes(locale) ? locale : 'en'
  if (!loaded.has(language)) {
    const response = await fetcher(`./assets/lang/${language}.json`)
    if (!response.ok) throw new Error(`Failed to load ${language} translations`)
    i18n.global.setLocaleMessage(language, await response.json())
    loaded.add(language)
  }
  i18n.global.locale.value = language
  return language
}

export async function loadCatalogs(fetcher = globalThis.fetch) {
  await Promise.all(supportedLanguages.map((locale) => loadLocale(locale, fetcher)))
}
