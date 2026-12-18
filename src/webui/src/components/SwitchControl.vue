<template>
  <label class="switch-control">
    <span class="visually-hidden">{{ label }}</span>
    <input
      type="checkbox"
      :checked="modelValue"
      :aria-label="label"
      :disabled="disabled"
      @change="$emit('update:modelValue', $event.target.checked)"
    />
    <span class="switch-track" aria-hidden="true"><span class="switch-thumb" /></span>
  </label>
</template>

<script setup>
defineProps({
  modelValue: { type: Boolean, default: false },
  label: { type: String, required: true },
  disabled: { type: Boolean, default: false },
})

defineEmits(['update:modelValue'])
</script>
