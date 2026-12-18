let callbackCounter = 0

function getUniqueCallbackName(prefix) {
  return `${prefix}_callback_${Date.now()}_${callbackCounter++}`
}

function getKsu() {
  return globalThis.ksu
}

export class BridgeUnavailableError extends Error {
  constructor(operation) {
    super(`${operation} bridge is not available on this manager`)
    this.name = 'BridgeUnavailableError'
    this.operation = operation
  }
}

export function exec(command, options = {}) {
  return new Promise((resolve, reject) => {
    const callbackName = getUniqueCallbackName('exec')
    const hostWindow = globalThis.window ?? globalThis

    hostWindow[callbackName] = (errno, stdout, stderr) => {
      delete hostWindow[callbackName]
      resolve({ errno, stdout, stderr })
    }

    try {
      const bridge = getKsu()
      if (typeof bridge?.exec !== 'function') {
        throw new BridgeUnavailableError('ksu.exec')
      }
      bridge.exec(command, JSON.stringify(options), callbackName)
    } catch (error) {
      delete hostWindow[callbackName]
      reject(error)
    }
  })
}

class EventStream {
  listeners = {}

  on(event, listener) {
    this.listeners[event] ??= []
    this.listeners[event].push(listener)
    return this
  }

  emit(event, ...args) {
    this.listeners[event]?.forEach((listener) => listener(...args))
  }
}

class ChildProcess extends EventStream {
  stdin = new EventStream()
  stdout = new EventStream()
  stderr = new EventStream()
}

export function spawn(command, args, options) {
  if (typeof args === 'undefined') {
    args = []
  } else if (!Array.isArray(args)) {
    options = args
    args = []
  }
  options ??= {}

  const child = new ChildProcess()
  const callbackName = getUniqueCallbackName('spawn')
  const hostWindow = globalThis.window ?? globalThis
  hostWindow[callbackName] = child
  child.on('exit', () => delete hostWindow[callbackName])

  try {
    const bridge = getKsu()
    if (typeof bridge?.spawn !== 'function') {
      throw new BridgeUnavailableError('ksu.spawn')
    }
    bridge.spawn(command, JSON.stringify(args), JSON.stringify(options), callbackName)
  } catch (error) {
    child.emit('error', error)
    delete hostWindow[callbackName]
  }

  return child
}

export function fullScreen(enabled) {
  const bridge = getKsu()
  if (typeof bridge?.fullScreen !== 'function') return false
  return bridge.fullScreen(enabled)
}

export function enableEdgeToEdge(enabled) {
  const bridge = getKsu()
  if (typeof bridge?.enableEdgeToEdge !== 'function') return
  return bridge.enableEdgeToEdge(enabled)
}

export function toast(message) {
  try {
    const bridge = getKsu()
    if (typeof bridge?.toast === 'function') {
      bridge.toast(String(message))
      return
    }
  } catch {
    // Keep the non-bridge fallback available when the manager toast fails.
  }
  console.log('[toast]', message)
}

export function moduleInfo() {
  try {
    const bridge = getKsu()
    if (typeof bridge?.moduleInfo === 'function') return bridge.moduleInfo()
  } catch {
    // Some manager builds expose a method that throws when unsupported.
  }
  return null
}

export function listPackages(type) {
  try {
    return JSON.parse(getKsu().listPackages(type))
  } catch {
    return []
  }
}

export function getPackagesInfo(packages) {
  try {
    if (typeof packages !== 'string') packages = JSON.stringify(packages)
    return JSON.parse(getKsu().getPackagesInfo(packages))
  } catch {
    return []
  }
}

export function getPackagesIcons(packages) {
  try {
    const bridge = getKsu()
    if (typeof bridge?.getPackagesIcons !== 'function') return null
    if (typeof packages !== 'string') packages = JSON.stringify(packages)
    return bridge.getPackagesIcons(packages)
  } catch {
    return null
  }
}

export function probeBridge(factory) {
  try {
    if (typeof factory !== 'function') return null
    const bridge = factory()
    return bridge && typeof bridge === 'object' ? bridge : null
  } catch {
    return null
  }
}

export function bridgeVersion(bridge) {
  try {
    if (typeof bridge?.version === 'function') return Number(bridge.version()) || 0
  } catch {
    // Invalid or unavailable bridge versions are represented as zero.
  }
  return 0
}

function getPackageManager() {
  return probeBridge(() => getKsu()?.pm?.())
}

export const pm = {
  get support() {
    const bridge = getPackageManager()
    return Boolean(bridge && (
      typeof bridge.version === 'function' ||
      typeof bridge.listPackages === 'function' ||
      typeof bridge.getPackagesInfo === 'function'
    ))
  },
  get version() {
    return bridgeVersion(getPackageManager())
  },
  listPackages(type) {
    try {
      return JSON.parse(getKsu().pm().listPackages(type))
    } catch {
      return []
    }
  },
  getPackagesInfo(packages) {
    try {
      if (typeof packages !== 'string') packages = JSON.stringify(packages)
      return JSON.parse(getKsu().pm().getPackagesInfo(packages))
    } catch {
      return []
    }
  },
}

export function exit() {
  const bridge = getKsu()
  if (typeof bridge?.exit === 'function') bridge.exit()
}
