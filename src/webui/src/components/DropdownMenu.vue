<template>
  <div class="relative">
    <div @click="toggle">
      <slot name="trigger" :is-open="isOpen"></slot>
    </div>

    <div v-if="isOpen" class="fixed inset-0 z-40" @click="close"></div>

    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="scale-95 opacity-0"
      enter-to-class="scale-100 opacity-100"
      leave-active-class="transition duration-100 ease-in"
      leave-from-class="scale-100 opacity-100"
      leave-to-class="scale-95 opacity-0"
    >
      <div
        v-show="isOpen"
        class="absolute top-full z-50 mt-1 w-max min-w-44 origin-top-right overflow-hidden rounded-2xl border border-divider bg-surface-container-high py-1 shadow-xl ltr:right-0 rtl:left-0"
      >
        <slot name="content" :close="close"></slot>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue'

const isOpen = ref(false)

function open() {
  isOpen.value = true
}

function close() {
  isOpen.value = false
}

function toggle() {
  isOpen.value = !isOpen.value
}

function handleKeydown(event) {
  if (event.key === 'Escape') close()
}

onMounted(() => {
  if (typeof document !== 'undefined') document.addEventListener('keydown', handleKeydown)
})

onBeforeUnmount(() => {
  if (typeof document !== 'undefined') document.removeEventListener('keydown', handleKeydown)
})

defineExpose({ open, close, toggle })
</script>
