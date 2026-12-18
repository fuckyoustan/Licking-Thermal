<template>
  <div class="flex justify-center items-center">
    <div
      class="animate-spin rounded-full border-4"
      :width="size"
      :height="size"
      :style="{
        width: `${size}px`,
        height: `${size}px`,
        borderColor: `color-mix(in srgb, ${color} 15%, transparent)`,
        borderTopColor: color,
      }"
    ></div>
  </div>
</template>

<script setup>
defineProps({
  size: {
    type: [String, Number],
    default: 40,
  },
  color: {
    type: String,
    default: 'currentColor',
  },
})

defineOptions({
  name: 'LoadingSpinner',
})
</script>
