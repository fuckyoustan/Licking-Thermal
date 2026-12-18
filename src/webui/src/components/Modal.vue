<template>
  <Transition name="modal" @after-enter="focusOnOpen" @after-leave="restoreFocus">
    <div
      v-if="open"
      ref="overlayElement"
      class="fixed inset-0 z-60 flex items-center justify-center bg-black/50 p-4"
      role="dialog"
      aria-modal="true"
      :aria-labelledby="labelledBy || undefined"
      tabindex="-1"
      @click="handleOutsideClick"
      @keydown="handleKeydown"
    >
      <div
        class="bg-surface rounded-2xl w-full max-w-md max-h-[80vh] flex flex-col overflow-hidden modal-container shadow-xl mx-3"
        @click.stop
      >
        <div v-if="title || $slots.header" class="p-6 pb-4 border-b border-outline-variant/0">
          <slot name="header">
            <h2 :id="labelledBy || undefined" class="text-2xl font-normal text-on-surface">
              {{ title }}
            </h2>
            <p v-if="description" class="mt-2 text-sm text-on-surface-variant">
              {{ description }}
            </p>
          </slot>
        </div>

        <div class="overflow-y-auto px-2">
          <slot />
        </div>

        <div v-if="$slots.actions" class="p-6 pt-4 flex justify-end gap-2">
          <slot name="actions" />
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup>
import { nextTick, ref, watch } from 'vue'

const props = defineProps({
  open: Boolean,
  title: String,
  description: String,
  labelledBy: {
    type: String,
    default: '',
  },
  closeOnOutsideClick: {
    type: Boolean,
    default: true,
  },
})

const emit = defineEmits(['close'])

const overlayElement = ref(null)
let previouslyFocused = null

function handleOutsideClick() {
  if (props.closeOnOutsideClick) emit('close')
}

function handleKeydown(event) {
  if (event.key === 'Escape') {
    emit('close')
    return
  }
  if (event.key === 'Tab' && overlayElement.value) {
    const focusables = overlayElement.value.querySelectorAll(
      'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    )
    if (focusables.length === 0) {
      event.preventDefault()
      return
    }
    const first = focusables[0]
    const last = focusables[focusables.length - 1]
    const active = document.activeElement
    if (event.shiftKey) {
      if (active === first || active === overlayElement.value) {
        event.preventDefault()
        last.focus()
      }
    } else if (active === last) {
      event.preventDefault()
      first.focus()
    }
  }
}

function focusOnOpen() {
  previouslyFocused = document.activeElement
  const target =
    overlayElement.value?.querySelector(
      'button:not([disabled]), a[href], input:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ) ?? overlayElement.value
  target?.focus()
}

function restoreFocus() {
  if (previouslyFocused?.focus) previouslyFocused.focus()
  previouslyFocused = null
}

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) await nextTick()
  },
)
</script>

<style scoped>
.modal-enter-active,
.modal-leave-active {
  transition: opacity 150ms cubic-bezier(0.2, 0, 0, 1);
}

.modal-enter-active .modal-container,
.modal-leave-active .modal-container {
  transition: transform 150ms cubic-bezier(0.2, 0, 0, 1);
}

.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}

.modal-enter-from .modal-container,
.modal-leave-to .modal-container {
  transform: scale(0.95);
}

@media (prefers-reduced-motion: reduce) {
  .modal-enter-active,
  .modal-leave-active,
  .modal-enter-active .modal-container,
  .modal-leave-active .modal-container {
    transition: none;
  }
}
</style>