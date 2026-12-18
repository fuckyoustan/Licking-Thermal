import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  ACTIVE_PACKAGES_PATH,
  APP_CONFIGS_PATH,
  loadAppSettings,
  loadInstalledApps,
  parseAppConfigRows,
  saveAppSettings,
  serializeAppConfigs,
} from './appRepository.js'

const { exec, getPackagesInfo, getPackagesIcons } = vi.hoisted(() => ({
  exec: vi.fn(),
  getPackagesInfo: vi.fn(),
  getPackagesIcons: vi.fn(),
}))

vi.mock('./ksuBridge.js', () => ({ exec, getPackagesInfo, getPackagesIcons }))

afterEach(() => {
  vi.clearAllMocks()
})

describe('app config files', () => {
  it('parses legacy three-field rows with the original default zone and AggHal values', () => {
    expect(parseAppConfigRows('game.alpha:1:stepwise\nmalformed:1')).toEqual({
      'game.alpha': {
        agg: true,
        policy: 'stepwise',
        zone: '1',
        aggHal: false,
        isCustomized: true,
      },
    })
  })

  it('serializes all active customized rows and preserves unrelated package settings', () => {
    const state = {
      activePackages: ['game.alpha', 'game.beta'],
      appConfigs: {
        'game.alpha': { agg: true, policy: 'stepwise', zone: '0', aggHal: true, isCustomized: true },
        'game.beta': { agg: false, policy: 'userspace', zone: '1', aggHal: false, isCustomized: true },
      },
    }

    expect(serializeAppConfigs(state)).toBe('game.alpha:1:stepwise:0:1\ngame.beta:0:userspace:1:0')
  })

  it('loads package membership and settings with defaults for a package with no config row', async () => {
    exec.mockImplementation(async (command) => {
      let stdout = ''
      if (command.includes('PornCategories.txt')) stdout = 'game.alpha\n'
      if (command.includes('AppConfigs.txt')) stdout = 'game.alpha:1:stepwise:0:1'
      return { errno: 0, stdout, stderr: '' }
    })

    await expect(loadAppSettings('game.beta')).resolves.toEqual({
      packageName: 'game.beta',
      enabled: false,
      agg: false,
      policy: 'stepwise',
      zone: '1',
      aggHal: false,
      isCustomized: false,
    })
  })

  it('loads third-party apps with UID and label enrichment and enabled-first sorting', async () => {
    exec.mockImplementation(async (command) => {
      let stdout = ''
      if (command.includes('PornCategories.txt')) stdout = 'game.beta'
      if (command === 'pm list packages -3') stdout = 'package:game.alpha\npackage:game.beta'
      if (command === 'pm list packages -U') stdout = 'package:game.alpha uid:10001\npackage:game.beta uid:10002'
      return { errno: 0, stdout, stderr: '' }
    })
    getPackagesInfo.mockImplementation((packages) => {
      const [packageName] = JSON.parse(packages)
      return [{ packageName, appLabel: packageName === 'game.alpha' ? 'Alpha' : 'Beta' }]
    })

    const result = await loadInstalledApps()

    expect(result.apps.map(({ packageName, uid, appLabel }) => [packageName, uid, appLabel])).toEqual([
      ['game.beta', '10002', 'Beta'],
      ['game.alpha', '10001', 'Alpha'],
    ])
  })

  it('keeps installed third-party apps when UID metadata is missing', async () => {
    exec.mockImplementation(async (command) => {
      let stdout = ''
      if (command === 'pm list packages -3') stdout = 'package:game.alpha\npackage:game.beta'
      if (command === 'pm list packages -U') stdout = 'package:game.alpha uid:10001'
      return { errno: 0, stdout, stderr: '' }
    })

    const result = await loadInstalledApps()

    expect(result.apps.map(({ packageName, uid }) => [packageName, uid])).toEqual([
      ['game.alpha', '10001'],
      ['game.beta', null],
    ])
  })

  it('writes current membership and customized settings to both module files', async () => {
    exec.mockImplementation(async (command) => ({
      errno: 0,
      stdout: command.includes('cat ' + ACTIVE_PACKAGES_PATH)
        ? 'game.alpha\ngame.beta'
        : command.includes('cat ' + APP_CONFIGS_PATH)
          ? 'game.alpha:0:stepwise:1:0\ngame.beta:0:userspace:1:0'
          : '',
      stderr: '',
    }))
    const state = {
      packageName: 'game.alpha',
      enabled: true,
      agg: true,
      policy: 'stepwise',
      zone: '0',
      aggHal: false,
      isCustomized: true,
      activePackages: ['game.alpha', 'game.beta'],
      appConfigs: {
        'game.alpha': { agg: true, policy: 'stepwise', zone: '0', aggHal: false, isCustomized: true },
        'game.beta': { agg: false, policy: 'userspace', zone: '1', aggHal: false, isCustomized: true },
      },
    }

    await saveAppSettings(state)

    expect(exec).toHaveBeenCalledTimes(4)
    expect(exec.mock.calls[2][0]).toContain('game.alpha:1:stepwise:0:0\ngame.beta:0:userspace:1:0')
    expect(exec.mock.calls[2][0]).toContain('/data/adb/modules/LickingT/AppConfigs.txt')
    expect(exec.mock.calls[3][0]).toContain('/data/adb/modules/LickingT/PornArchive/PornCategories.txt')
  })

  it('preserves inactive customized and malformed rows when saving another app', async () => {
    exec.mockImplementation(async (command) => ({
      errno: 0,
      stdout: command.includes('cat ' + ACTIVE_PACKAGES_PATH) ? 'game.alpha' :
        command.includes('cat ' + APP_CONFIGS_PATH)
          ? 'game.alpha:0:stepwise:1:0\ninactive.game:1:future-policy:0:1:future-field\nmalformed:row'
          : '',
      stderr: '',
    }))

    await saveAppSettings({
      packageName: 'game.alpha',
      enabled: true,
      agg: true,
      policy: 'stepwise',
      zone: '0',
      aggHal: false,
      isCustomized: true,
    })

    const configWrite = exec.mock.calls.find(([command]) => command.includes(' > ' + APP_CONFIGS_PATH))[0]
    expect(configWrite).toContain('game.alpha:1:stepwise:0:0\ninactive.game:1:future-policy:0:1:future-field\nmalformed:row')
  })

  it('preserves unknown trailing fields when updating an existing app row', async () => {
    exec.mockImplementation(async (command) => ({
      errno: 0,
      stdout: command.includes('cat ' + ACTIVE_PACKAGES_PATH)
        ? 'game.alpha'
        : command.includes('cat ' + APP_CONFIGS_PATH)
          ? 'game.alpha:0:stepwise:1:0:vendor-extension:42'
          : '',
      stderr: '',
    }))

    await saveAppSettings({
      packageName: 'game.alpha',
      enabled: true,
      agg: true,
      policy: 'userspace',
      zone: '0',
      aggHal: true,
      isCustomized: true,
    })

    const configWrite = exec.mock.calls.find(([command]) => command.includes(' > ' + APP_CONFIGS_PATH))[0]
    expect(configWrite).toContain('game.alpha:1:userspace:0:1:vendor-extension:42')
  })
})
