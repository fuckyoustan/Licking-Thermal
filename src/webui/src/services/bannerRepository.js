import { exec } from './ksuBridge.js'

export const MAX_BANNER_SIZE = 5 * 1024 * 1024
const MODULE_DIR = '/data/adb/modules/LickingT'
const BANNER_BACKUP_GLOB = '/data/adb/licking_banner.*'
const CHUNK_SIZE = 90000
const TYPE_EXTENSIONS = {
  'image/png': 'png',
  'image/gif': 'gif',
  'image/webp': 'webp',
  'image/bmp': 'bmp',
  'image/avif': 'avif',
  'image/x-icon': 'ico',
  'image/vnd.microsoft.icon': 'ico',
}

function shellQuote(value) {
  return `'${String(value).replaceAll("'", "'\\''")}'`
}

async function run(command) {
  const result = await exec(command)
  if (result.errno !== 0) throw new Error(result.stderr || `Exit ${result.errno}`)
  return String(result.stdout ?? '').trim()
}

function imageExtension(file) {
  const match = String(file.name || '').toLowerCase().match(/\.(png|jpe?g|gif|webp|bmp|avif|ico)$/)
  if (match) return match[1] === 'jpeg' ? 'jpg' : match[1]
  if (file.type === 'image/jpeg') return 'jpg'
  return TYPE_EXTENSIONS[file.type] || 'png'
}

export function validateBannerFile(file) {
  if (!file) return 'bannerReadFailed'
  const hasImageType = /^image\//i.test(file.type || '')
  const hasImageExtension = /\.(png|jpe?g|gif|webp|bmp|avif|ico)$/i.test(file.name || '')
  if (!hasImageType && !hasImageExtension) return 'bannerBadType'
  if (file.size > MAX_BANNER_SIZE) return 'bannerTooBig'
  return null
}

function readDataUrl(file) {
  const Reader = globalThis.FileReader || globalThis.window?.FileReader
  if (!Reader) return Promise.reject(new Error('FileReader is not available'))
  return new Promise((resolve, reject) => {
    const reader = new Reader()
    reader.onload = () => typeof reader.result === 'string'
      ? resolve(reader.result)
      : reject(new Error('FileReader returned no image data'))
    reader.onerror = () => reject(reader.error || new Error('Failed to read banner image'))
    reader.readAsDataURL(file)
  })
}

async function detectBannerDirectory() {
  const hint = (globalThis.location?.pathname || globalThis.window?.location?.pathname || '').match(/\/(webroot|webui)\//)?.[1]
  const order = hint === 'webui'
    ? [`${MODULE_DIR}/webui`, `${MODULE_DIR}/webroot`]
    : [`${MODULE_DIR}/webroot`, `${MODULE_DIR}/webui`]
  try {
    const directory = await run(`for d in ${order.join(' ')}; do if [ -f "$d/index.html" ]; then echo "$d"; break; fi; done`)
    if (directory) return directory
  } catch {
    // Fall back to the module's conventional WebUI directory.
  }
  return `${MODULE_DIR}/webroot`
}

function decodedSize(base64) {
  const padding = base64.endsWith('==') ? 2 : base64.endsWith('=') ? 1 : 0
  return Math.floor(base64.length / 4) * 3 - padding
}

async function writeBannerFile(base64, extension, directory) {
  const targets = [
    `${directory}/banner_custom.${extension}`,
    `/data/adb/licking_banner.${extension}`,
  ]
  await run(`mkdir -p ${shellQuote(directory)}`)
  for (const target of targets) {
    await run(`: > ${shellQuote(`${target}.b64`)}`)
    for (let offset = 0; offset < base64.length; offset += CHUNK_SIZE) {
      const chunk = base64.slice(offset, offset + CHUNK_SIZE)
      await run(`printf '%s' '${chunk}' >> ${shellQuote(`${target}.b64`)}`)
    }
    await run(`base64 -d ${shellQuote(`${target}.b64`)} > ${shellQuote(target)} && rm -f ${shellQuote(`${target}.b64`)}`)
  }
  const size = await run(`wc -c < ${shellQuote(targets[0])}`)
  return Number.parseInt(size, 10) === decodedSize(base64)
}

export async function saveCustomBanner(file) {
  const validationError = validateBannerFile(file)
  if (validationError) return { persisted: false, error: validationError }

  let dataUrl
  try {
    dataUrl = await readDataUrl(file)
  } catch (error) {
    return { persisted: false, error: 'bannerReadFailed', cause: error }
  }

  const separator = dataUrl.indexOf(',')
  if (separator < 0) return { persisted: false, error: 'bannerReadFailed' }
  const base64 = dataUrl.slice(separator + 1)
  try {
    const persisted = await writeBannerFile(base64, imageExtension(file), await detectBannerDirectory())
    try {
      globalThis.localStorage?.setItem('licking_banner_data', dataUrl)
      if (persisted) globalThis.localStorage?.setItem('licking_banner_custom', '1')
    } catch {
      // The served image and persistent backup remain the primary copies.
    }
    return { persisted, src: persisted ? `./banner_custom.${imageExtension(file)}?t=${Date.now()}` : dataUrl }
  } catch (error) {
    try {
      globalThis.localStorage?.setItem('licking_banner_data', dataUrl)
    } catch {
      // Return the in-memory data URL even if local storage is disabled.
    }
    return { persisted: false, src: dataUrl, error: 'bannerSaveFailed', cause: error }
  }
}

export async function loadCustomBanner() {
  try {
    const directory = await detectBannerDirectory()
    let file = await run(`ls ${shellQuote(directory)}/banner_custom.* 2>/dev/null | head -n1`)
    if (!file) {
      await run(`b=$(ls ${BANNER_BACKUP_GLOB} 2>/dev/null | head -n1); if [ -n "$b" ]; then cp "$b" "${directory}/banner_custom.\${b##*.}"; fi`)
      file = await run(`ls ${shellQuote(directory)}/banner_custom.* 2>/dev/null | head -n1`)
    }
    if (file) return { src: `./${file.split('/').pop()}?t=${Date.now()}`, isCustom: true }
  } catch {
    // Local data URL remains the fallback when privileged file access fails.
  }
  try {
    const data = globalThis.localStorage?.getItem('licking_banner_data')
    if (data) return { src: data, isCustom: true }
  } catch {
    // Use the default banner when storage is unavailable.
  }
  return { src: './assets/banner.jpg', isCustom: false }
}

export async function resetCustomBanner() {
  try {
    const directory = await detectBannerDirectory()
    await run(`rm -f ${shellQuote(directory)}/banner_custom.* ${MODULE_DIR}/webroot/banner_custom.* ${MODULE_DIR}/webui/banner_custom.* ${BANNER_BACKUP_GLOB} 2>/dev/null`)
  } catch {
    // Reset browser state even when privileged file cleanup is unavailable.
  }
  try {
    globalThis.localStorage?.removeItem('licking_banner_custom')
    globalThis.localStorage?.removeItem('licking_banner_data')
  } catch {
    // Ignore unavailable storage.
  }
  return { src: './assets/banner.jpg', isCustom: false }
}
