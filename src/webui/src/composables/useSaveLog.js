import { ref } from 'vue'
import { useThermalStore } from '../stores/thermal.js'

export function useSaveLog() {
  const thermal = useThermalStore()
  const status = ref('idle')
  const error = ref('')

  async function run() {
    status.value = 'loading'
    error.value = ''
    try {
      await thermal.saveLog()
      status.value = 'success'
    } catch (failure) {
      error.value = String(failure?.message || failure)
      status.value = 'error'
    }
  }

  function reset() {
    status.value = 'idle'
    error.value = ''
  }

  return { status, error, run, reset }
}
