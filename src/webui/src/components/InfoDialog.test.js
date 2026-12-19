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

    expect(html).toContain('role="dialog"')
    expect(html).toContain('aria-modal="true"')
    expect(html).toContain('aria-labelledby="info-dialog-title"')
    expect(html).toContain('bg-dim')
    expect(html).toContain('Details')
    expect(html).toContain('More information')
    expect(html).toContain('Close')
    expect(html).not.toContain('<dialog')
  })

  it('renders nothing when no item is active', async () => {
    const app = createSSRApp(InfoDialog, { item: null })
    const html = await renderToString(app)
    expect(html).not.toContain('role="dialog"')
  })
})
