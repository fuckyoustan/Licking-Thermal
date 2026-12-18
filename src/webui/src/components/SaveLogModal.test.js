import { ref } from 'vue'
import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useSaveLog } from '../composables/useSaveLog.js'
import SaveLogModal from './SaveLogModal.vue'

vi.mock('../composables/useSaveLog.js', () => ({ useSaveLog: vi.fn() }))

function saveLogState(status, error = '') {
  return {
    status: ref(status),
    error: ref(error),
    run: vi.fn(),
    reset: vi.fn(),
  }
}

async function renderModal(open = true) {
  const app = createSSRApp(SaveLogModal, { open })
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en: {} }, missingWarn: false, fallbackWarn: false }))
  return renderToString(app)
}

beforeEach(() => {
  vi.clearAllMocks()
})

describe('SaveLogModal', () => {
  it('shows a spinner while the log export is loading', async () => {
    useSaveLog.mockReturnValue(saveLogState('loading'))

    const html = await renderModal()

    expect(html).toContain('role="dialog"')
    expect(html).toContain('saveLogExporting')
    expect(html).toContain('animate-spin')
    expect(html).not.toContain('btnClose')
    expect(html).not.toContain('/sdcard/Download/LickT.log')
  })

  it('shows the destination path and close action on success', async () => {
    useSaveLog.mockReturnValue(saveLogState('success'))

    const html = await renderModal()

    expect(html).toContain('saveLogSuccess')
    expect(html).toContain('/sdcard/Download/LickT.log')
    expect(html).toContain('btnClose')
    expect(html).not.toContain('animate-spin')
  })

  it('explains a missing log file and other export failures', async () => {
    useSaveLog.mockReturnValue(saveLogState('error', 'Log file not found'))
    const missing = await renderModal()
    expect(missing).toContain('toastLogNotFound')
    expect(missing).toContain('Log file not found')
    expect(missing).toContain('btnClose')

    useSaveLog.mockReturnValue(saveLogState('error', 'Permission denied'))
    const failed = await renderModal()
    expect(failed).toContain('toastLogSaveFailed')
    expect(failed).toContain('Permission denied')
    expect(failed).toContain('btnClose')
  })

  it('renders no dialog while closed', async () => {
    useSaveLog.mockReturnValue(saveLogState('idle'))

    const html = await renderModal(false)

    expect(html).not.toContain('role="dialog"')
  })
})
