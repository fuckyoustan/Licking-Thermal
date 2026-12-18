import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  readGlobalConfig,
  setPanicDisabled,
  writeConfigValue,
  writeGlobalZonePolicy,
} from './thermalRepository.js'

function stubExec(responses = []) {
  const commands = []
  vi.stubGlobal('window', globalThis)
  vi.stubGlobal('ksu', {
    exec: vi.fn((command, _options, callbackName) => {
      commands.push(command)
      const response = responses.shift() ?? { errno: 0, stdout: '', stderr: '' }
      queueMicrotask(() => globalThis[callbackName](response.errno, response.stdout, response.stderr))
    }),
  })
  return commands
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('Thermal global configuration', () => {
  it('parses existing values and maps MODE=auto to automatic', async () => {
    stubExec([{ errno: 0, stdout: 'MODE=auto\nHAL=1\nAggHal=0\nDISABLE_PANIC=1\nZONE=0\nCharge=1\n' }])

    await expect(readGlobalConfig()).resolves.toEqual({
      mode: 'automatic',
      hal: true,
      aggHal: false,
      disablePanic: true,
      zone: '0',
      charge: true,
    })
  })

  it('uses the legacy defaults for missing or unknown config values', async () => {
    stubExec([{ errno: 0, stdout: 'MODE=unexpected\nZONE=\n' }])

    await expect(readGlobalConfig()).resolves.toEqual({
      mode: 'static',
      hal: false,
      aggHal: false,
      disablePanic: false,
      zone: '1',
      charge: false,
    })
  })

  it('writes the persisted MODE=auto value for the automatic UI mode', async () => {
    const commands = stubExec()

    await writeConfigValue('MODE', 'automatic')

    expect(commands).toHaveLength(1)
    expect(commands[0]).toContain('MODE=auto')
    expect(commands[0]).toContain('/data/adb/modules/LickingT/thermal.conf')
  })

  it('writes the selected policy to every thermal zone and the module zpolicy file', async () => {
    const commands = stubExec()

    await writeGlobalZonePolicy('0', 'step_wise')

    expect(commands).toEqual([
      'for z in /sys/class/thermal/thermal_zone*; do chmod 644 "$z/policy"; echo "step_wise" > "$z/policy"; done',
      'echo "step_wise" > /data/adb/modules/LickingT/zpolicy',
      expect.stringContaining('echo "ZONE=0" >> "/data/adb/modules/LickingT/thermal.conf"'),
    ])
  })

  it('does not persist panic config when the privileged panic operation fails', async () => {
    const commands = stubExec([{ errno: 1, stdout: '', stderr: 'permission denied' }])

    await expect(setPanicDisabled(true)).rejects.toThrow('permission denied')

    expect(commands).toHaveLength(1)
    expect(commands[0]).toContain('/proc/sys/kernel/printk')
  })
})
