<template>
  <component
    :is="as"
    class="pressable ripple-host relative overflow-hidden"
    v-bind="$attrs"
    @pointerdown="handlePointerDown"
  >
    <slot />
    <span
      v-for="ripple in ripples"
      :key="ripple.id"
      class="ripple"
      :style="{ left: ripple.left, top: ripple.top, width: ripple.size, height: ripple.size }"
      aria-hidden="true"
    />
  </component>
</template>

<script setup>
import { ref } from 'vue'

defineOptions({ inheritAttrs: false })

defineProps({
  as: {
    type: String,
    default: 'button',
  },
})

let nextRippleId = 0
const ripples = ref([])

function handlePointerDown(event) {
  if (event.button !== undefined && event.button !== 0) return
  const host = event.currentTarget
  if (!(host instanceof HTMLElement)) return

  const bounds = host.getBoundingClientRect()
  const size = Math.max(bounds.width, bounds.height) * 1.6
  const ripple = {
    id: nextRippleId++,
    left: `${event.clientX - bounds.left - size / 2}px`,
    top: `${event.clientY - bounds.top - size / 2}px`,
    size: `${size}px`,
  }
  ripples.value = [...ripples.value, ripple]
  setTimeout(() => {
    ripples.value = ripples.value.filter((entry) => entry.id !== ripple.id)
  }, 450)
}
</script>

<style scoped>
.ripple {
  position: absolute;
  border-radius: 9999px;
  background: currentColor;
  opacity: 0.16;
  pointer-events: none;
  transform: scale(0);
  animation: miuix-ripple 420ms cubic-bezier(0.2, 0, 0, 1) forwards;
}

@keyframes miuix-ripple {
  to {
    transform: scale(1);
    opacity: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .ripple {
    display: none;
  }
}
</style>
