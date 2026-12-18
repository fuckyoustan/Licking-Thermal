import { exec, getPackagesIcons, getPackagesInfo } from './ksuBridge.js'

export const APP_CONFIGS_PATH = '/data/adb/modules/LickingT/AppConfigs.txt'
export const ACTIVE_PACKAGES_PATH = '/data/adb/modules/LickingT/PornArchive/PornCategories.txt'

const FALLBACK_POLICY = 'stepwise'
export const FALLBACK_APP_ICON = 'data:image/svg+xml;charset=UTF-8,%3csvg xmlns=%22http://www.w3.org/2000/svg%22 viewBox=%220 0 24 24%22 fill=%22none%22 stroke=%22%2379747E%22 stroke-width=%221.5%22%3e%3cpath d=%22M4 6a2 2 0 012-2h12a2 2 0 012 2v12a2 0 01-2 2H6a2 0 01-2-2V6z%22/%3e%3ccircle cx=%2212%22 cy=%2212%22 r=%223%22/%3e%3c/svg%3e'

async function run(command) {
  const { errno, stdout, stderr } = await exec(command)
  if (errno !== 0) throw new Error(stderr || `Exit ${errno}`)
  return String(stdout ?? '').trim()
}

async function readAppFiles() {
  const [activeText, configText] = await Promise.all([
    run(`cat ${ACTIVE_PACKAGES_PATH} || true`),
    run(`cat ${APP_CONFIGS_PATH} || true`),
  ])
  const activePackages = activeText.split('\n').map((line) => line.trim()).filter(Boolean)
  return { activePackages, appConfigs: parseAppConfigRows(configText), configText }
}

export function parseAppConfigRows(contents) {
  const configs = {}
  for (const line of String(contents ?? '').split('\n')) {
    const parts = line.trim().split(':')
    if (parts.length < 3 || !parts[0]) continue
    configs[parts[0]] = {
      agg: parts[1] === '1',
      policy: parts[2],
      zone: parts.length === 3 ? '1' : parts[3] || '1',
      aggHal: parts.length > 4 ? parts[4] === '1' : false,
      isCustomized: true,
    }
  }
  return configs
}

export function serializeAppConfigs({ activePackages = [], appConfigs = {} }) {
  return activePackages.flatMap((packageName) => {
    const config = appConfigs[packageName]
    if (!config?.isCustomized) return []
    return [`${packageName}:${config.agg ? '1' : '0'}:${config.policy}:${config.zone || '1'}:${config.aggHal ? '1' : '0'}`]
  }).join('\n')
}

function quoteShellText(value) {
  return String(value).replace(/'/g, "'\\''")
}

function parsePackageInfo(result) {
  if (typeof result === 'string') {
    try {
      return JSON.parse(result)
    } catch {
      return []
    }
  }
  return result
}

export async function loadInstalledApps() {
  const [{ activePackages, appConfigs }, thirdPartyOutput, packagesOutput] = await Promise.all([
    readAppFiles(),
    run('pm list packages -3'),
    run('pm list packages -U'),
  ])
  const thirdParty = new Set(thirdPartyOutput.split('\n').map((line) => line.replace('package:', '').trim()).filter(Boolean))
  const uids = new Map()
  for (const line of packagesOutput.split('\n')) {
    const match = line.match(/^package:(\S+)(?:\s+uid:(\d+))?$/)
    if (match?.[2]) uids.set(match[1], match[2])
  }
  const packages = [...thirdParty].map((packageName) => ({
    packageName,
    uid: uids.get(packageName) ?? null,
    appLabel: packageName,
    iconUrl: `ksu://icon/${packageName}`,
    fallbackIcon: FALLBACK_APP_ICON,
  }))

  await Promise.all(packages.map(async (app) => {
    try {
      const info = parsePackageInfo(await getPackagesInfo(JSON.stringify([app.packageName])))
      const metadata = Array.isArray(info) ? info[0] : info?.[app.packageName] ?? info
      const label = metadata?.appLabel || metadata?.label || metadata?.appName
      if (label) app.appLabel = label
    } catch {
      // Package metadata is optional; package name remains the visible label.
    }
  }))

  packages.sort((left, right) => {
    const leftEnabled = activePackages.includes(left.packageName)
    const rightEnabled = activePackages.includes(right.packageName)
    if (leftEnabled !== rightEnabled) return leftEnabled ? -1 : 1
    return left.appLabel.localeCompare(right.appLabel)
  })

  return { apps: packages, activePackages, appConfigs }
}

export async function loadAppSettings(packageName) {
  const { activePackages, appConfigs } = await readAppFiles()
  return {
    packageName,
    enabled: activePackages.includes(packageName),
    agg: appConfigs[packageName]?.agg ?? false,
    policy: appConfigs[packageName]?.policy ?? FALLBACK_POLICY,
    zone: appConfigs[packageName]?.zone ?? '1',
    aggHal: appConfigs[packageName]?.aggHal ?? false,
    isCustomized: appConfigs[packageName]?.isCustomized ?? false,
  }
}

export async function saveAppSettings(state) {
  const { packageName, activePackages: suppliedActivePackages, appConfigs: suppliedConfigs } = state
  const stored = await readAppFiles()
  const activePackages = new Set(suppliedActivePackages ?? stored.activePackages)
  if (state.enabled) activePackages.add(packageName)
  else activePackages.delete(packageName)

  const appConfigs = { ...stored.appConfigs, ...(suppliedConfigs ?? {}) }
  appConfigs[packageName] = {
    agg: state.agg,
    policy: state.policy,
    zone: state.zone,
    aggHal: state.aggHal,
    isCustomized: state.isCustomized,
  }

  const configText = mergeAppConfigRows(stored.configText, packageName, appConfigs[packageName])
  const packageText = [...activePackages].join('\n')
  await run(`printf %s '${quoteShellText(configText)}' > ${APP_CONFIGS_PATH}`)
  await run(`printf %s '${quoteShellText(packageText)}' > ${ACTIVE_PACKAGES_PATH}`)
}

function mergeAppConfigRows(contents, packageName, config) {
  const source = String(contents ?? '')
  const lineEnding = source.includes('\r\n') ? '\r\n' : '\n'
  const trailingNewline = /\r?\n$/.test(source)
  const rows = source.split(/\r?\n/)
  if (trailingNewline) rows.pop()
  if (source === '') rows.length = 0

  let found = false
  const updatedRows = rows.flatMap((row) => {
    if (row.split(':', 1)[0].trim() !== packageName) return [row]
    found = true
    if (!config.isCustomized) return []
    const parts = row.split(':')
    const unknownFields = parts.slice(5)
    return [`${packageName}:${config.agg ? '1' : '0'}:${config.policy}:${config.zone || '1'}:${config.aggHal ? '1' : '0'}${unknownFields.length ? `:${unknownFields.join(':')}` : ''}`]
  })

  if (config.isCustomized && !found) {
    updatedRows.push(`${packageName}:${config.agg ? '1' : '0'}:${config.policy}:${config.zone || '1'}:${config.aggHal ? '1' : '0'}`)
  }

  const result = updatedRows.join(lineEnding)
  return trailingNewline && result ? `${result}${lineEnding}` : result
}

export async function resolvePackageIcon(packageName) {
  try {
    let icons = await getPackagesIcons([packageName])
    icons = parsePackageInfo(icons)
    const icon = icons?.[packageName]
    if (icon) return `data:image/png;base64,${icon}`
  } catch {
    // The package icon bridge is optional on some manager builds.
  }
  return FALLBACK_APP_ICON
}
