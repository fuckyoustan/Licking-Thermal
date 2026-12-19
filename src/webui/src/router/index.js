import { createRouter, createWebHashHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import AppsView from '../views/AppsView.vue'
import AppSettingsView from '../views/AppSettingsView.vue'
import SettingsView from '../views/SettingsView.vue'

export const routes = [
  { path: '/', name: 'Home', component: HomeView },
  { path: '/apps', name: 'Apps', component: AppsView },
  { path: '/apps/:packageName', name: 'AppSettings', component: AppSettingsView },
  { path: '/settings', name: 'Settings', component: SettingsView },
  { path: '/:pathMatch(.*)*', redirect: { name: 'Home' } },
]

export function createAppRouter(history = createWebHashHistory()) {
  return createRouter({ history, routes })
}
