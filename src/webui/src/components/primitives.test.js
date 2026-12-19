import { createSSRApp, h } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { describe, expect, it } from 'vitest'
import DropdownMenu from './DropdownMenu.vue'
import LoadingSpinner from './LoadingSpinner.vue'
import MenuItem from './MenuItem.vue'
import Modal from './Modal.vue'
import RadioButton from './RadioButton.vue'
import Ripple from './Ripple.vue'
import ToggleSwitch from './ToggleSwitch.vue'
import ChevronRight from './icons/ChevronRight.vue'

async function render(component, props = {}, slot) {
  const app = createSSRApp({
    render: () => {
      if (typeof slot === 'function') return h(component, props, { default: slot })
      if (typeof slot === 'string') {
        return h(component, props, { default: () => h('div', { innerHTML: slot }) })
      }
      return h(component, props)
    },
  })
  return renderToString(app)
}

describe('MIUIX shared primitives', () => {
  it('renders ToggleSwitch checked, unchecked and disabled states', async () => {
    const checked = await render(ToggleSwitch, { modelValue: true, label: 'Monet Colors' })
    expect(checked).toContain('type="checkbox"')
    expect(checked).toContain('checked')
    expect(checked).toContain('aria-label="Monet Colors"')
    expect(checked).toContain('bg-primary')
    expect(checked).toContain('translate-x-[25px]')

    const unchecked = await render(ToggleSwitch, { modelValue: false, disabled: true, label: 'Blur' })
    expect(unchecked).toContain('disabled')
    expect(unchecked).toContain('bg-secondary')
    expect(unchecked).toContain('translate-x-[4px]')
  })

  it('renders RadioButton checked and disabled state', async () => {
    const html = await render(RadioButton, {
      name: 'lang',
      value: 'id',
      modelValue: 'id',
      label: 'Bahasa Indonesia',
    })
    expect(html).toContain('type="radio"')
    expect(html).toContain('checked')
    expect(html).toContain('Bahasa Indonesia')
    expect(html).toContain('border-primary')

    const disabled = await render(RadioButton, {
      name: 'lang',
      value: 'ja',
      modelValue: 'id',
      label: '日本語',
      disabled: true,
    })
    expect(disabled).toContain('disabled')
    expect(disabled).toContain('border-outline')
  })

  it('renders Modal only when open with dialog semantics', async () => {
    const closed = await render(Modal, { open: false }, () => h('p', 'Body'))
    expect(closed).not.toContain('Body')

    const open = await render(Modal, { open: true, labelledBy: 'save-log-title' }, () =>
      h('p', 'Body'),
    )
    expect(open).toContain('role="dialog"')
    expect(open).toContain('aria-modal="true"')
    expect(open).toContain('aria-labelledby="save-log-title"')
    expect(open).toContain('Body')
  })

  it('renders a spinner and an icon with the requested size', async () => {
    expect(await render(LoadingSpinner, { size: 32 })).toContain('width="32"')
    expect(await render(ChevronRight, { size: 22 })).toContain('width="22"')
  })

  it('renders Ripple, DropdownMenu and MenuItem primitives', async () => {
    const ripple = await render(Ripple, { as: 'button', disabled: true }, () => 'Action')
    expect(ripple).toContain('<button')
    expect(ripple).toContain('disabled')
    expect(ripple).toContain('ripple-host')
    expect(ripple).toContain('pressable')
    expect(ripple).toContain('Action')

    const dropdownApp = createSSRApp({
      render: () =>
        h(
          DropdownMenu,
          null,
          {
            trigger: () => h('button', 'Menu trigger'),
            content: () => h('p', 'Menu body'),
          },
        ),
    })
    const dropdown = await renderToString(dropdownApp)
    expect(dropdown).toContain('Menu trigger')
    expect(dropdown).toContain('Menu body')
    expect(dropdown).toContain('rounded-2xl')

    const item = await render(MenuItem, {}, () => 'Launch app')
    expect(item).toContain('<button')
    expect(item).toContain('Launch app')
  })
})
