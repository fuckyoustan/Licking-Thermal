import { afterEach, describe, expect, it, vi } from 'vitest'
import { exec } from './ksuBridge.js'
import { loadCustomBanner, resetCustomBanner, saveCustomBanner, validateBannerFile } from './bannerRepository.js'

vi.mock('./ksuBridge.js', () => ({ exec: vi.fn() }))

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('custom banner repository', () => {
  it('accepts supported images up to 5 MiB and rejects unsupported or oversized files', () => {
    expect(validateBannerFile({ name: 'banner.webp', type: 'image/webp', size: 5 * 1024 * 1024 })).toBeNull()
    expect(validateBannerFile({ name: 'banner.txt', type: 'text/plain', size: 10 })).toBe('bannerBadType')
    expect(validateBannerFile({ name: 'banner.png', type: 'image/png', size: 5 * 1024 * 1024 + 1 })).toBe('bannerTooBig')
  })

  it('writes base64 in safe chunks to the served folder and persistent backup', async () => {
    vi.stubGlobal('window', {
      location: { pathname: '/modules/LickingT/webroot/index.html' },
      FileReader: class {
        readAsDataURL() { this.result = `data:image/png;base64,${'A'.repeat(180000)}`; this.onload() }
      },
    })
    vi.stubGlobal('localStorage', { setItem: vi.fn() })
    vi.mocked(exec).mockImplementation(async (command) => ({
      errno: 0,
      stdout: command.startsWith('wc -c') ? '135000' : '',
      stderr: '',
    }))

    const result = await saveCustomBanner({ name: 'banner.png', type: 'image/png', size: 135000 })

    expect(result.persisted).toBe(true)
    const chunkWrites = vi.mocked(exec).mock.calls.map(([command]) => command).filter((command) => command.startsWith("printf '%s'"))
    expect(chunkWrites).toHaveLength(4)
    expect(chunkWrites.every((command) => command.length < 90100)).toBe(true)
    expect(vi.mocked(exec).mock.calls.some(([command]) => command.includes('/data/adb/licking_banner.png'))).toBe(true)
    expect(localStorage.setItem).toHaveBeenCalledWith('licking_banner_custom', '1')
  })

  it('restores a banner from the persistent backup when the served copy is absent', async () => {
    vi.stubGlobal('window', { location: { pathname: '/modules/LickingT/webroot/index.html' } })
    const directory = '/data/adb/modules/LickingT/webroot'
    let listCount = 0
    vi.mocked(exec).mockImplementation(async (command) => {
      if (command.startsWith('for d in')) return { errno: 0, stdout: `${directory}\n`, stderr: '' }
      if (command.startsWith('ls ')) {
        listCount += 1
        return { errno: 0, stdout: listCount === 1 ? '' : `${directory}/banner_custom.webp\n`, stderr: '' }
      }
      return { errno: 0, stdout: '', stderr: '' }
    })

    const banner = await loadCustomBanner()

    expect(banner.src).toMatch(/^\.\/banner_custom\.webp\?t=/)
    const restoreCommand = vi.mocked(exec).mock.calls.map(([command]) => command).find((command) => command.startsWith('b=$(ls'))
    expect(restoreCommand).toContain(`"${directory}/banner_custom.\${b##*.}"`)
  })

  it('removes served and backup banner copies and localStorage state on reset', async () => {
    vi.stubGlobal('window', { location: { pathname: '/modules/LickingT/webroot/index.html' } })
    vi.stubGlobal('localStorage', { removeItem: vi.fn() })
    const directory = '/data/adb/modules/LickingT/webroot'
    vi.mocked(exec).mockImplementation(async (command) => ({
      errno: 0,
      stdout: command.startsWith('for d in') ? `${directory}\n` : '',
      stderr: '',
    }))

    await expect(resetCustomBanner()).resolves.toEqual({ src: './assets/banner.jpg', isCustom: false })

    const removeCommand = vi.mocked(exec).mock.calls.map(([command]) => command).find((command) => command.startsWith('rm -f'))
    expect(removeCommand).toContain(`'${directory}'/banner_custom.*`)
    expect(removeCommand).toContain('/data/adb/licking_banner.*')
    expect(localStorage.removeItem).toHaveBeenCalledWith('licking_banner_custom')
    expect(localStorage.removeItem).toHaveBeenCalledWith('licking_banner_data')
  })
})
