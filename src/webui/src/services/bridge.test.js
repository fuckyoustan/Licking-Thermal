import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  BridgeUnavailableError,
  bridgeVersion,
  enableEdgeToEdge,
  exec,
  exit,
  fullScreen,
  getPackagesIcons,
  getPackagesInfo,
  listPackages,
  moduleInfo,
  pm,
  probeBridge,
  spawn,
  toast,
} from './ksuBridge.js'

afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('exec', () => {
  it('serializes options, resolves callback data, and removes the callback', async () => {
    let callbackName
    const bridgeExec = vi.fn((command, options, callback) => {
      expect(command).toBe('cat /proc/version')
      expect(options).toBe(JSON.stringify({ cwd: '/' }))
      callbackName = callback
    })
    vi.stubGlobal('window', globalThis)
    vi.stubGlobal('ksu', { exec: bridgeExec })

    const resultPromise = exec('cat /proc/version', { cwd: '/' })
    expect(typeof globalThis[callbackName]).toBe('function')
    globalThis[callbackName](0, 'Linux', '')

    await expect(resultPromise).resolves.toEqual({ errno: 0, stdout: 'Linux', stderr: '' })
    expect(globalThis[callbackName]).toBeUndefined()
  })

  it('rejects with a clear error and removes the callback when exec is unavailable', async () => {
    vi.stubGlobal('window', globalThis)
    vi.stubGlobal('ksu', undefined)

    await expect(exec('true')).rejects.toBeInstanceOf(BridgeUnavailableError)
    expect(Object.keys(globalThis).filter((key) => key.startsWith('exec_callback_'))).toEqual([])
  })
})

describe('spawn', () => {
  it('serializes arguments and options, forwards events, and cleans up on exit', () => {
    let callbackName
    const bridgeSpawn = vi.fn((command, args, options, callback) => {
      expect(command).toBe('pm')
      expect(args).toBe(JSON.stringify(['list', 'packages']))
      expect(options).toBe(JSON.stringify({ cwd: '/' }))
      callbackName = callback
    })
    vi.stubGlobal('window', globalThis)
    vi.stubGlobal('ksu', { spawn: bridgeSpawn })
    const child = spawn('pm', ['list', 'packages'], { cwd: '/' })
    const onData = vi.fn()
    const onExit = vi.fn()
    child.stdout.on('data', onData)
    child.on('exit', onExit)

    expect(globalThis[callbackName]).toBe(child)
    child.stdout.emit('data', 'package:example.app')
    child.emit('exit', 0)

    expect(onData).toHaveBeenCalledWith('package:example.app')
    expect(onExit).toHaveBeenCalledWith(0)
    expect(globalThis[callbackName]).toBeUndefined()
  })

  it('supports the command plus options overload and emits bridge errors', () => {
    let callbackName
    const bridgeSpawn = vi.fn((command, args, options, callback) => {
      expect(args).toBe('[]')
      expect(options).toBe(JSON.stringify({ cwd: '/tmp' }))
      callbackName = callback
    })
    vi.stubGlobal('window', globalThis)
    vi.stubGlobal('ksu', { spawn: bridgeSpawn })
    const child = spawn('id', { cwd: '/tmp' })
    const onError = vi.fn()
    child.on('error', onError)

    const error = new Error('spawn failed')
    globalThis[callbackName].emit('error', error)

    expect(onError).toHaveBeenCalledWith(error)
  })
})

describe('optional manager methods', () => {
  it('uses fullscreen false and edge-to-edge no-op when methods are unavailable', () => {
    vi.stubGlobal('ksu', {})

    expect(fullScreen(true)).toBe(false)
    expect(enableEdgeToEdge(true)).toBeUndefined()
  })

  it('forwards fullscreen and edge-to-edge values when methods are available', () => {
    const bridge = { fullScreen: vi.fn(() => true), enableEdgeToEdge: vi.fn() }
    vi.stubGlobal('ksu', bridge)

    expect(fullScreen(true)).toBe(true)
    enableEdgeToEdge(false)

    expect(bridge.fullScreen).toHaveBeenCalledWith(true)
    expect(bridge.enableEdgeToEdge).toHaveBeenCalledWith(false)
  })

  it('uses manager toast when available and console fallback otherwise', () => {
    const managerToast = vi.fn()
    vi.stubGlobal('ksu', { toast: managerToast })
    toast(42)
    expect(managerToast).toHaveBeenCalledWith('42')

    vi.stubGlobal('ksu', {})
    const log = vi.spyOn(console, 'log').mockImplementation(() => {})
    toast('saved')
    expect(log).toHaveBeenCalledWith('[toast]', 'saved')
  })

  it('returns module info or null when unavailable or throwing', () => {
    vi.stubGlobal('ksu', { moduleInfo: () => ({ version: '1.0' }) })
    expect(moduleInfo()).toEqual({ version: '1.0' })

    vi.stubGlobal('ksu', { moduleInfo: () => { throw new Error('unsupported') } })
    expect(moduleInfo()).toBeNull()
  })

  it('parses package results and safely returns empty arrays for missing or invalid responses', () => {
    vi.stubGlobal('ksu', {
      listPackages: (type) => JSON.stringify([type]),
      getPackagesInfo: (packages) => packages,
    })

    expect(listPackages('-3')).toEqual(['-3'])
    expect(getPackagesInfo(['example.app'])).toEqual(['example.app'])

    vi.stubGlobal('ksu', { listPackages: () => 'invalid', getPackagesInfo: () => 'invalid' })
    expect(listPackages('-3')).toEqual([])
    expect(getPackagesInfo(['example.app'])).toEqual([])
  })

  it('returns optional package icons without requiring a manager API', async () => {
    const icons = { 'example.app': 'base64data' }
    const getIcons = vi.fn(() => Promise.resolve(icons))
    vi.stubGlobal('ksu', { getPackagesIcons: getIcons })

    await expect(getPackagesIcons(['example.app'])).resolves.toBe(icons)
    expect(getIcons).toHaveBeenCalledWith(JSON.stringify(['example.app']))

    vi.stubGlobal('ksu', {})
    expect(getPackagesIcons(['example.app'])).toBeNull()
  })

  it('probes optional bridges defensively and parses versions', () => {
    expect(probeBridge(() => { throw new Error('unsupported') })).toBeNull()
    expect(bridgeVersion({ version: () => '4' })).toBe(4)
    expect(bridgeVersion({ version: () => { throw new Error('unsupported') } })).toBe(0)
    vi.stubGlobal('ksu', { pm: () => ({ listPackages: () => '[]' }) })
    expect(pm.support).toBe(true)
    expect(pm.listPackages('-3')).toEqual([])
  })

  it('calls manager exit when available', () => {
    const managerExit = vi.fn()
    vi.stubGlobal('ksu', { exit: managerExit })

    exit()

    expect(managerExit).toHaveBeenCalledOnce()
  })
})
