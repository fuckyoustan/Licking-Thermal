import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import {
  checkFastChargeSupport,
  readDeviceInfo,
  readGlobalConfig,
  readStatus,
  readThermalPolicies,
  saveLog,
  setPanicDisabled,
  writeConfigValue,
  writeGlobalZonePolicy,
} from '../services/thermalRepository.js'
import { useThermalStore } from './thermal.js'

vi.mock('../services/thermalRepository.js', () => ({
  checkFastChargeSupport: vi.fn(),
  readDeviceInfo: vi.fn(),
  readGlobalConfig: vi.fn(),
  readStatus: vi.fn(),
  readThermalPolicies: vi.fn(),
  saveLog: vi.fn(),
  setPanicDisabled: vi.fn(),
  writeConfigValue: vi.fn(),
  writeGlobalZonePolicy: vi.fn(),
}))

beforeEach(() => {
  setActivePinia(createPinia())
  vi.clearAllMocks()
})

afterEach(() => {
  vi.useRealTimers()
})

describe('Thermal store', () => {
  it('loads device, status, config, policies, and fast-charge capability', async () => {
    vi.mocked(readDeviceInfo).mockResolvedValue({ version: '2.0', model: 'Device', android: '15', chipset: 'board', kernel: 'kernel' })
    vi.mocked(readStatus).mockResolvedValue({ status: 'Horny', pid: '1234' })
    vi.mocked(readGlobalConfig).mockResolvedValue({ mode: 'automatic', hal: true, aggHal: false, disablePanic: true, zone: '0', charge: true })
    vi.mocked(readThermalPolicies).mockResolvedValue({ options: ['stepwise'], current: 'stepwise' })
    vi.mocked(checkFastChargeSupport).mockResolvedValue(true)
    const store = useThermalStore()

    await store.load()

    expect(store.loading).toBe(false)
    expect(store.status).toBe('Horny')
    expect(store.pid).toBe('1234')
    expect(store.deviceInfo.model).toBe('Device')
    expect(store.mode).toBe('automatic')
    expect(store.policyOptions).toEqual(['stepwise'])
    expect(store.fastChargeSupported).toBe(true)
  })

  it('reports unavailable status and an error when privileged status reads fail', async () => {
    vi.mocked(readDeviceInfo).mockResolvedValue({ version: '1', model: 'm', android: 'a', chipset: 'c', kernel: 'k' })
    vi.mocked(readStatus).mockRejectedValue(new Error('bridge unavailable'))
    vi.mocked(readGlobalConfig).mockResolvedValue({ mode: 'static', hal: false, aggHal: false, disablePanic: false, zone: '1', charge: false })
    vi.mocked(readThermalPolicies).mockResolvedValue({ options: [], current: '' })
    vi.mocked(checkFastChargeSupport).mockResolvedValue(false)
    const store = useThermalStore()

    await store.load()

    expect(store.status).toBe('Unknown')
    expect(store.pid).toBeNull()
    expect(store.error).toContain('bridge unavailable')
  })

  it('updates panic state only after the repository action succeeds', async () => {
    vi.mocked(setPanicDisabled).mockRejectedValue(new Error('write failed'))
    const store = useThermalStore()
    store.disablePanic = false

    await expect(store.setPanicDisabled(true)).rejects.toThrow('write failed')

    expect(store.disablePanic).toBe(false)
  })

  it('refreshes status immediately and clears its five-second timer on stop', async () => {
    vi.useFakeTimers()
    vi.mocked(readStatus).mockResolvedValue({ status: 'NotHorny', pid: null })
    const store = useThermalStore()
    const refresh = vi.spyOn(store, 'refreshStatus')

    store.startStatusRefresh()
    await vi.waitFor(() => expect(refresh).toHaveBeenCalledOnce())
    await vi.advanceTimersByTimeAsync(5000)
    expect(refresh).toHaveBeenCalledTimes(2)

    store.stopStatusRefresh()
    await vi.advanceTimersByTimeAsync(5000)
    expect(refresh).toHaveBeenCalledTimes(2)
  })
})
