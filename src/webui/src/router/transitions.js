const TOP_LEVEL_PATHS = new Set(['/', '/apps', '/settings'])

export function getPageTransition(fromPath = '', toPath = '') {
  if (TOP_LEVEL_PATHS.has(fromPath) && TOP_LEVEL_PATHS.has(toPath)) return ''

  const fromParentPrefix = fromPath === '/' ? '' : fromPath
  if (toPath.startsWith(fromParentPrefix) && toPath.length > fromPath.length) {
    return 'page-open'
  }

  const toParentPrefix = toPath === '/' ? '' : toPath
  if (fromPath.startsWith(toParentPrefix) && fromPath.length > toPath.length) {
    return 'page-close'
  }

  return ''
}
