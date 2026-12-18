import { exec } from './ksuBridge.js'

export const SUPPORT_URL = 'https://t.me/EverythingAboutArchive/221'
export const GITHUB_URL = 'https://github.com/fuckyoustan'
export const TELEGRAM_URL = 'tg://resolve?domain=EverythingAboutArchive'
export const ALLOWED_EXTERNAL_URLS = [SUPPORT_URL, GITHUB_URL, TELEGRAM_URL]

const PACKAGE_NAME_PATTERN = /^[A-Za-z][\w]*(\.\w+)+$/

export function isValidPackageName(packageName) {
  return typeof packageName === 'string' && PACKAGE_NAME_PATTERN.test(packageName)
}

function assertValidPackageName(packageName) {
  if (!isValidPackageName(packageName)) throw new Error('Invalid package name')
}

function shellQuote(value) {
  return `'${String(value).replaceAll("'", "'\\''")}'`
}

export async function launchApp(packageName) {
  assertValidPackageName(packageName)
  return exec(`monkey -p ${shellQuote(packageName)} -c android.intent.category.LAUNCHER 1`)
}

export async function openAppInfo(packageName) {
  assertValidPackageName(packageName)
  return exec(
    `am start -a android.settings.APPLICATION_DETAILS_SETTINGS -d ${shellQuote(`package:${packageName}`)}`,
  )
}

export async function openUrl(url) {
  if (!ALLOWED_EXTERNAL_URLS.includes(url)) throw new Error('Unsupported URL')
  return exec(`am start -a android.intent.action.VIEW -d ${shellQuote(url)}`)
}
