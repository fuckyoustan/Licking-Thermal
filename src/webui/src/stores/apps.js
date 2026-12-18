import { defineStore } from 'pinia'
import { loadInstalledApps, saveAppSettings } from '../services/appRepository.js'

const DEFAULT_APP_CONFIG = {
  agg: false,
  policy: 'stepwise',
  zone: '1',
  aggHal: false,
  isCustomized: false,
}

export const useAppsStore = defineStore('apps', {
  state: () => ({
    loading: false,
    error: null,
    apps: [],
    searchQuery: '',
    activePackages: [],
    appConfigs: {},
  }),
  getters: {
    filteredApps(state) {
      const query = state.searchQuery.trim().toLocaleLowerCase()
      return state.apps
        .filter((app) => {
          const label = (app.appLabel || app.packageName).toLocaleLowerCase()
          const packageName = app.packageName.toLocaleLowerCase()
          return !query || label.includes(query) || packageName.includes(query)
        })
        .sort((left, right) => {
          const leftEnabled = state.activePackages.includes(left.packageName)
          const rightEnabled = state.activePackages.includes(right.packageName)
          if (leftEnabled !== rightEnabled) return leftEnabled ? -1 : 1
          return (left.appLabel || left.packageName).localeCompare(right.appLabel || right.packageName)
        })
    },
  },
  actions: {
    async loadApps() {
      this.loading = true
      this.error = null
      try {
        const result = await loadInstalledApps()
        this.apps = result.apps
        this.activePackages = result.activePackages
        this.appConfigs = { ...result.appConfigs }
        for (const app of this.apps) {
          this.appConfigs[app.packageName] ??= { ...DEFAULT_APP_CONFIG }
        }
      } catch (error) {
        this.error = error?.message || String(error)
      } finally {
        this.loading = false
      }
    },

    async saveAppSettings(packageName) {
      const config = this.appConfigs[packageName] ?? { ...DEFAULT_APP_CONFIG }
      await saveAppSettings({
        packageName,
        enabled: this.activePackages.includes(packageName),
        ...config,
        activePackages: [...this.activePackages],
        appConfigs: { ...this.appConfigs },
      })
    },

    async updateSetting(packageName, key, value) {
      const previousPackages = [...this.activePackages]
      const previousConfig = this.appConfigs[packageName]
      const hadConfig = Boolean(previousConfig)
      const nextConfig = { ...DEFAULT_APP_CONFIG, ...previousConfig }

      if (key === 'enabled') {
        this.activePackages = value
          ? [...new Set([...this.activePackages, packageName])]
          : this.activePackages.filter((item) => item !== packageName)
      } else {
        nextConfig[key] = value
        this.appConfigs[packageName] = nextConfig
      }

      try {
        await this.saveAppSettings(packageName)
      } catch (error) {
        this.activePackages = previousPackages
        if (hadConfig) this.appConfigs[packageName] = previousConfig
        else delete this.appConfigs[packageName]
        throw error
      }
    },
  },
})
