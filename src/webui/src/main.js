import { createApp } from 'vue'
import App from './App.vue'
import './assets/main.css'
import { createPinia } from 'pinia'
import { createAppRouter } from './router/index.js'
import { i18n, loadCatalogs } from './i18n/index.js'

async function start() {
  try {
    await loadCatalogs()
  } catch (error) {
    console.error('Unable to load language catalogs', error)
  }

  const app = createApp(App)
  app.use(createPinia())
  app.use(createAppRouter())
  app.use(i18n)
  app.mount('#app')
}

void start()
