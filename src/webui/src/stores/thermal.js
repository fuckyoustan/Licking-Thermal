import { defineStore } from 'pinia'
import {
  checkFastChargeSupport,
  readDeviceInfo,
  readGlobalConfig,
  readStatus,
  readThermalPolicies,
  saveLog,
  setPanicDisabled as persistPanicDisabled,
  writeConfigValue,
  writeGlobalZonePolicy,
} from '../services/thermalRepository.js'

const UNKNOWN_DEVICE = {
  version: 'Unknown',
  model: 'Unknown',
  android: 'Unknown',
  chipset: 'Unknown',
  kernel: 'Unknown',
}

export const useThermalStore = defineStore('thermal', {
  state: () => ({
    loading: true,
    error: null,
    status: 'Unknown',
    pid: null,
    deviceInfo: { ...UNKNOWN_DEVICE },
    mode: 'automatic',
    hal: false,
    aggHal: false,
    disablePanic: false,
    zone: '1',
    charge: false,
    policyOptions: [],
    currentPolicy: '',
    fastChargeSupported: null,
    statusTimer: null,
  }),
  actions: {
    async load() {
      this.loading = true
      this.error = null
      const results = await Promise.allSettled([
        readDeviceInfo(),
        readStatus(),
        readGlobalConfig(),
        readThermalPolicies(),
        checkFastChargeSupport(),
      ])
      const errors = []

      if (results[0].status === 'fulfilled') this.deviceInfo = results[0].value
      else {
        this.deviceInfo = { ...UNKNOWN_DEVICE }
        errors.push(results[0].reason)
      }

      if (results[1].status === 'fulfilled') {
        this.status = results[1].value.status || 'Unknown'
        this.pid = results[1].value.pid || null
      } else {
        this.status = 'Unknown'
        this.pid = null
        errors.push(results[1].reason)
      }

      if (results[2].status === 'fulfilled') Object.assign(this, results[2].value)
      else errors.push(results[2].reason)

      if (results[3].status === 'fulfilled') {
        this.policyOptions = results[3].value.options
        this.currentPolicy = results[3].value.current
      } else errors.push(results[3].reason)

      if (results[4].status === 'fulfilled') this.fastChargeSupported = results[4].value
      else errors.push(results[4].reason)

      this.error = errors.map((error) => error?.message || String(error)).join('; ') || null
      this.loading = false
    },

    async refreshStatus() {
      try {
        const result = await readStatus()
        this.status = result.status || 'Unknown'
        this.pid = result.pid || null
        this.error = null
      } catch (error) {
        this.status = 'Unknown'
        this.pid = null
        this.error = error?.message || String(error)
      }
    },

    startStatusRefresh() {
      this.stopStatusRefresh()
      void this.refreshStatus()
      this.statusTimer = setInterval(() => void this.refreshStatus(), 5000)
    },

    stopStatusRefresh() {
      if (this.statusTimer !== null) clearInterval(this.statusTimer)
      this.statusTimer = null
    },

    async setConfig(key, value, stateKey) {
      await writeConfigValue(key, value)
      if (stateKey) this[stateKey] = value === '1' ? true : value === '0' ? false : value
    },

    async setMode(mode) {
      await writeConfigValue('MODE', mode)
      this.mode = mode
    },

    async setZonePolicy(zone, policy) {
      await writeGlobalZonePolicy(zone, policy)
      this.zone = zone
      this.currentPolicy = policy
    },

    async setPanicDisabled(disabled) {
      await persistPanicDisabled(disabled)
      this.disablePanic = disabled
    },

    saveLog() {
      return saveLog()
    },
  },
})
