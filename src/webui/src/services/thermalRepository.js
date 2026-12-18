import { exec } from './ksuBridge.js'

export const CONFIG_FILE_PATH = '/data/adb/modules/LickingT/thermal.conf'
export const STATUS_FILE_PATH = '/data/adb/modules/LickingT/CurrentState'
export const SERVICE_FILE_PATH = '/data/adb/modules/LickingT/service.sh'
export const ZPOLICY_FILE_PATH = '/data/adb/modules/LickingT/zpolicy'
export const LOG_FILE_PATH = '/data/adb/modules/LickingT/LickT.log'
export const LOG_DESTINATION_PATH = '/sdcard/Download/LickT.log'
export const FAST_CHARGE_CACHE_KEY = 'licking_fastcharge_support'

const DEFAULT_CONFIG = {
  mode: 'automatic',
  hal: false,
  aggHal: false,
  disablePanic: false,
  zone: '1',
  charge: false,
}

const DEFAULT_POLICIES = ['stepwise', 'userspace', 'power_allocator']

async function run(command) {
  const { errno, stdout, stderr } = await exec(command)
  if (errno !== 0) throw new Error(stderr || `Exit ${errno}`)
  return String(stdout ?? '').trim()
}

function parseBoolean(value) {
  return value === '1'
}

export async function readDeviceInfo() {
  const [version, model, android, chipset, kernel] = await Promise.all([
    run("grep '^version=' /data/adb/modules/LickingT/module.prop 2>/dev/null || echo 'version=Unknown'")
      .then((value) => value.replace(/^version=/, '').trim()),
    run("getprop ro.product.model || echo 'Unknown'"),
    run("getprop ro.build.version.release || echo 'Unknown'"),
    run("getprop ro.board.platform || echo 'Unknown'"),
    run('uname -r || echo \'Unknown\''),
  ])

  return { version, model, android, chipset, kernel }
}

export async function readStatus() {
  const [status, pid] = await Promise.all([
    run(`cat ${STATUS_FILE_PATH} || echo "Unknown"`),
    run(`pgrep -f ${SERVICE_FILE_PATH} || echo ""`),
  ])
  return { status, pid: pid || null }
}

export async function readGlobalConfig() {
  const contents = await run(`cat ${CONFIG_FILE_PATH} || true`)
  const values = { ...DEFAULT_CONFIG }

  for (const line of contents.split('\n')) {
    const separator = line.indexOf('=')
    if (separator < 0) continue
    const key = line.slice(0, separator).trim()
    const value = line.slice(separator + 1).trim()
    switch (key) {
      case 'MODE':
        values.mode = value.toLowerCase() === 'auto' ? 'automatic' : 'static'
        break
      case 'HAL':
        values.hal = parseBoolean(value)
        break
      case 'AggHal':
        values.aggHal = parseBoolean(value)
        break
      case 'DISABLE_PANIC':
        values.disablePanic = parseBoolean(value)
        break
      case 'ZONE':
        values.zone = value || DEFAULT_CONFIG.zone
        break
      case 'Charge':
        values.charge = parseBoolean(value)
        break
    }
  }

  return values
}

export async function writeConfigValue(key, value) {
  const storedValue = key === 'MODE' && value === 'automatic' ? 'auto' : value
  await run(`
    if [ ! -f "${CONFIG_FILE_PATH}" ]; then touch "${CONFIG_FILE_PATH}"; fi;
    if grep -q "^${key}=" "${CONFIG_FILE_PATH}"; then
      sed -i "s/^${key}=.*/${key}=${storedValue}/" "${CONFIG_FILE_PATH}"
    else
      echo "${key}=${storedValue}" >> "${CONFIG_FILE_PATH}"
    fi
  `)
}

export async function checkFastChargeSupport() {
  const cached = globalThis.localStorage?.getItem(FAST_CHARGE_CACHE_KEY)
  if (cached === 'true' || cached === 'false') return cached === 'true'

  let supported = false
  try {
    const result = await run('ls /sys/class/power_supply/*/constant_charge_current_max /sys/class/power_supply/*/input_current_limit /sys/class/power_supply/*/input_voltage_limit /sys/class/power_supply/*/siop_level /sys/class/power_supply/*/temp_warm /sys/class/power_supply/*/charge_control_limit 2>/dev/null || true')
    supported = result !== ''
  } catch {
    supported = false
  }
  globalThis.localStorage?.setItem(FAST_CHARGE_CACHE_KEY, String(supported))
  return supported
}

export async function readThermalPolicies() {
  try {
    const [available, current] = await Promise.all([
      run('cat /sys/class/thermal/thermal_zone0/available_policies'),
      run('cat /sys/class/thermal/thermal_zone0/policy'),
    ])
    return {
      options: available.split(/\s+/).filter(Boolean),
      current,
    }
  } catch {
    return { options: [...DEFAULT_POLICIES], current: '' }
  }
}

export async function writeGlobalZonePolicy(zone, policy) {
  await run(`for z in /sys/class/thermal/thermal_zone*; do chmod 644 "$z/policy"; echo "${policy}" > "$z/policy"; done`)
  await run(`echo "${policy}" > ${ZPOLICY_FILE_PATH}`)
  await writeConfigValue('ZONE', zone)
}

export async function setPanicDisabled(disabled) {
  const value = disabled ? '0' : '1'
  const printkValue = disabled ? '0 0 0 0' : '1 1 1 1'
  const devkmsgValue = disabled ? 'off' : 'on'
  const panicScript = `
    (
    write_val() {
        [ -f "$1" ] && { chmod +w "$1" 2>/dev/null; echo "$2" > "$1" 2>/dev/null; }
    }

    IONICE=""; command -v ionice >/dev/null 2>&1 && IONICE="ionice -c3"
    nice -n 19 $IONICE find /proc/sys/ /sys/ \\( -name '*panic*' -o -name 'exception-trace' -o -name 'sched_schedstats' -o -name 'tracing_on' -o -name 'log_ecn_error' -o -name 'snapshot_crashdumper' -o -name 'use_spi_crc' \\) 2>/dev/null | while read -r path; do
        write_val "$path" "${value}"
    done

    write_val "/proc/sys/kernel/printk" "${printkValue}"
    write_val "/proc/sys/kernel/printk_devkmsg" "${devkmsgValue}"
    ) >/dev/null 2>&1 &
  `
  await run(panicScript)
  await writeConfigValue('DISABLE_PANIC', disabled ? '1' : '0')
}

export async function saveLog() {
  const exists = await run(`[ -f '${LOG_FILE_PATH}' ] && echo 1 || echo 0`)
  if (exists !== '1') throw new Error('Log file not found')
  await run(`mkdir -p /sdcard/Download && cp '${LOG_FILE_PATH}' '${LOG_DESTINATION_PATH}'`)
}
