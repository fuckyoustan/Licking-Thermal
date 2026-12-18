import { createRouter, createWebHashHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import AppsView from '../views/AppsView.vue'
import AppSettingsView from '../views/AppSettingsView.vue'
import SettingsView from '../views/SettingsView.vue'
import ThermalSettingsView from '../views/ThermalSettingsView.vue'
import ModeZoneSettingsView from '../views/ModeZoneSettingsView.vue'
import AppearanceSettingsView from '../views/AppearanceSettingsView.vue'
import LanguageSettingsView from '../views/LanguageSettingsView.vue'
import DeveloperSettingsView from '../views/DeveloperSettingsView.vue'

export const routes = [
  { path: '/', name: 'Home', component: HomeView },
  { path: '/apps', name: 'Apps', component: AppsView },
  { path: '/apps/:packageName', name: 'AppSettings', component: AppSettingsView },
  { path: '/settings', name: 'Settings', component: SettingsView },
  { path: '/settings/thermal', name: 'ThermalSettings', component: ThermalSettingsView },
  { path: '/settings/mode-zone', name: 'ModeZoneSettings', component: ModeZoneSettingsView },
  { path: '/settings/appearance', name: 'AppearanceSettings', component: AppearanceSettingsView },
  { path: '/settings/language', name: 'LanguageSettings', component: LanguageSettingsView },
  { path: '/settings/developer', name: 'DeveloperSettings', component: DeveloperSettingsView },
  { path: '/:pathMatch(.*)*', redirect: { name: 'Home' } },
]

export function createAppRouter(history = createWebHashHistory()) {
  return createRouter({ history, routes })
}
