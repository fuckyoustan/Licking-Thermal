import { describe, expect, it } from 'vitest'
import en from '../../public/assets/lang/en.json'
import id from '../../public/assets/lang/id.json'
import ja from '../../public/assets/lang/ja.json'
import jv from '../../public/assets/lang/jv.json'

const catalogs = { en, id, ja, jv }

const requiredKeys = [
  'settingsThermalTitle',
  'settingsThermalDesc',
  'settingsThermalNote',
  'settingsModeZoneTitle',
  'settingsModeZoneDesc',
  'settingsAppearanceDesc',
  'settingsLanguageDesc',
  'settingsDeveloperDesc',
  'settingsLinks',
  'settingsSectionOthers',
  'asLaunchApp',
  'asAppInfo',
  'asMoreActions',
  'saveLogExporting',
  'saveLogSuccess',
  'btnClose',
]

function flatten(value, prefix = '') {
  return Object.entries(value).reduce((entries, [key, entry]) => {
    const path = prefix ? `${prefix}.${key}` : key
    if (entry && typeof entry === 'object' && !Array.isArray(entry)) {
      return { ...entries, ...flatten(entry, path) }
    }
    return { ...entries, [path]: entry }
  }, {})
}

const english = flatten(en)
const englishKeys = Object.keys(english).sort()

describe('locale catalogs', () => {
  for (const [name, catalog] of Object.entries(catalogs)) {
    it(`matches the English key set for ${name}`, () => {
      expect(Object.keys(flatten(catalog)).sort()).toEqual(englishKeys)
    })

    it(`has no empty values for ${name}`, () => {
      for (const [key, value] of Object.entries(flatten(catalog))) {
        expect(typeof value, key).toBe('string')
        expect(value.trim(), key).not.toBe('')
      }
    })
  }

  it('contains the added locale keys used by the WebUI', () => {
    for (const key of requiredKeys) {
      expect(english[key], key).toBeTruthy()
    }
  })
})
