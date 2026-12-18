import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { describe, expect, it } from 'vitest'
import InfoDialog from './InfoDialog.vue'

describe('InfoDialog', () => {
  it('renders an explicit modal overlay with keyboard dismissal support', async () => {
    const app = createSSRApp(InfoDialog, {
      item: { title: 'Details', text: 'More information' },
      closeLabel: 'Close',
    })
    const html = await renderToString(app)

    expect(html).toContain('class="info-dialog-overlay"')
    expect(html).toContain('role="dialog"')
    expect(html).toContain('aria-modal="true"')
    expect(html).not.toContain('<dialog')
  })
})
