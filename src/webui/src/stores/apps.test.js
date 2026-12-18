import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { loadInstalledApps, saveAppSettings } from '../services/appRepository.js'
import { useAppsStore } from './apps.js'

vi.mock('../services/appRepository.js', () => ({
  loadInstalledApps: vi.fn(),
  loadAppSettings: vi.fn(),
  saveAppSettings: vi.fn(),
}))

beforeEach(() => {
  setActivePinia(createPinia())
  vi.clearAllMocks()
})

describe('Apps store', () => {
  it('loads package/config state and filters by both label and package name', async () => {
    vi.mocked(loadInstalledApps).mockResolvedValue({
      apps: [
        { packageName: 'game.alpha', appLabel: 'Alpha', uid: '10001' },
        { packageName: 'game.beta', appLabel: 'Beta', uid: '10002' },
      ],
      activePackages: ['game.beta'],
      appConfigs: { 'game.beta': { agg: true, policy: 'stepwise', zone: '0', aggHal: false, isCustomized: true } },
    })
    const store = useAppsStore()

    await store.loadApps()
    expect(store.activePackages).toEqual(['game.beta'])
    expect(store.appConfigs['game.beta'].agg).toBe(true)
    expect(store.filteredApps.map(({ packageName }) => packageName)).toEqual(['game.beta', 'game.alpha'])

    store.searchQuery = 'ALPHA'
    expect(store.filteredApps.map(({ packageName }) => packageName)).toEqual(['game.alpha'])
    store.searchQuery = 'game.beta'
    expect(store.filteredApps.map(({ packageName }) => packageName)).toEqual(['game.beta'])
  })

  it('saves the selected package with full active membership and config state', async () => {
    vi.mocked(loadInstalledApps).mockResolvedValue({
      apps: [{ packageName: 'game.alpha', appLabel: 'Alpha' }],
      activePackages: ['game.alpha'],
      appConfigs: { 'game.alpha': { agg: true, policy: 'stepwise', zone: '1', aggHal: false, isCustomized: true } },
    })
    const store = useAppsStore()
    await store.loadApps()

    await store.saveAppSettings('game.alpha')

    expect(saveAppSettings).toHaveBeenCalledWith(expect.objectContaining({
      packageName: 'game.alpha',
      enabled: true,
      activePackages: ['game.alpha'],
      appConfigs: expect.objectContaining({ 'game.alpha': expect.objectContaining({ agg: true }) }),
    }))
  })

  it('restores an app setting when the bridge save fails', async () => {
    vi.mocked(loadInstalledApps).mockResolvedValue({
      apps: [{ packageName: 'game.alpha', appLabel: 'Alpha' }],
      activePackages: ['game.alpha'],
      appConfigs: { 'game.alpha': { agg: false, policy: 'stepwise', zone: '1', aggHal: false, isCustomized: true } },
    })
    vi.mocked(saveAppSettings).mockRejectedValueOnce(new Error('permission denied'))
    const store = useAppsStore()
    await store.loadApps()

    await expect(store.updateSetting('game.alpha', 'agg', true)).rejects.toThrow('permission denied')

    expect(store.appConfigs['game.alpha'].agg).toBe(false)
  })

  it('restores app enable state when the bridge save fails', async () => {
    vi.mocked(loadInstalledApps).mockResolvedValue({
      apps: [{ packageName: 'game.alpha', appLabel: 'Alpha' }],
      activePackages: [],
      appConfigs: {},
    })
    vi.mocked(saveAppSettings).mockRejectedValueOnce(new Error('permission denied'))
    const store = useAppsStore()
    await store.loadApps()

    await expect(store.updateSetting('game.alpha', 'enabled', true)).rejects.toThrow('permission denied')

    expect(store.activePackages).toEqual([])
  })

  it('exposes loading failures without removing current app state', async () => {
    vi.mocked(loadInstalledApps).mockRejectedValueOnce(new Error('bridge unavailable'))
    const store = useAppsStore()

    await store.loadApps()

    expect(store.loading).toBe(false)
    expect(store.error).toBe('bridge unavailable')
    expect(store.apps).toEqual([])
  })
})
