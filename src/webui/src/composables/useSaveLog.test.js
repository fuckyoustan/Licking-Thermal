import { beforeEach, describe, expect, it, vi } from 'vitest'

const { saveLog } = vi.hoisted(() => ({ saveLog: vi.fn() }))

vi.mock('../stores/thermal.js', () => ({
  useThermalStore: () => ({ saveLog }),
}))

import { useSaveLog } from './useSaveLog.js'

beforeEach(() => {
  vi.clearAllMocks()
})

describe('useSaveLog', () => {
  it('moves from loading to success when the log is saved', async () => {
    saveLog.mockResolvedValue()
    const { status, error, run } = useSaveLog()

    const pending = run()
    expect(status.value).toBe('loading')
    await pending
    expect(status.value).toBe('success')
    expect(error.value).toBe('')
  })

  it('reports failure and resets back to idle', async () => {
    saveLog.mockRejectedValue(new Error('Log file not found'))
    const { status, error, run, reset } = useSaveLog()

    await run()
    expect(status.value).toBe('error')
    expect(error.value).toBe('Log file not found')
    reset()
    expect(status.value).toBe('idle')
    expect(error.value).toBe('')
  })
})
