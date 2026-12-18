import { beforeEach, describe, expect, it, vi } from 'vitest'

const { exec } = vi.hoisted(() => ({ exec: vi.fn() }))

vi.mock('./ksuBridge.js', () => ({ exec }))

import {
  ALLOWED_EXTERNAL_URLS,
  GITHUB_URL,
  SUPPORT_URL,
  TELEGRAM_URL,
  isValidPackageName,
  launchApp,
  openAppInfo,
  openUrl,
} from './androidIntents.js'

beforeEach(() => {
  vi.clearAllMocks()
})

describe('Android intents', () => {
  it('rejects invalid package names instead of executing shell commands', async () => {
    await expect(launchApp('com.example; rm -rf /')).rejects.toThrow('Invalid package name')
    await expect(openAppInfo('single')).rejects.toThrow('Invalid package name')
    expect(exec).not.toHaveBeenCalled()
  })

  it('validates package names with Encore package rules', () => {
    expect(isValidPackageName('com.example.game')).toBe(true)
    expect(isValidPackageName('single')).toBe(false)
    expect(isValidPackageName('1com.example')).toBe(false)
    expect(isValidPackageName('com..example')).toBe(false)
  })

  it('launches apps and opens app info with Encore intent commands', async () => {
    await launchApp('com.example.game')
    expect(exec).toHaveBeenLastCalledWith(
      "monkey -p 'com.example.game' -c android.intent.category.LAUNCHER 1",
    )
    await openAppInfo('com.example.game')
    expect(exec).toHaveBeenLastCalledWith(
      "am start -a android.settings.APPLICATION_DETAILS_SETTINGS -d 'package:com.example.game'",
    )
  })

  it('opens only allowlisted external URLs', async () => {
    expect(ALLOWED_EXTERNAL_URLS).toEqual([SUPPORT_URL, GITHUB_URL, TELEGRAM_URL])
    await expect(openUrl('https://evil.example')).rejects.toThrow('Unsupported URL')
    expect(exec).not.toHaveBeenCalled()
    await openUrl(SUPPORT_URL)
    expect(exec).toHaveBeenCalledWith(`am start -a android.intent.action.VIEW -d '${SUPPORT_URL}'`)
  })
})
