<template>
  <label
    class="inline-flex shrink-0 items-center"
    :class="disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer'"
  >
    <input
      :id="switchId"
      type="checkbox"
      class="peer sr-only"
      :checked="modelValue"
      :disabled="disabled"
      :aria-label="label || undefined"
      @change="handleChange"
    />
    <span
      class="relative inline-flex h-7 w-[49px] items-center rounded-full transition-colors duration-200 peer-focus-visible:ring-2 peer-focus-visible:ring-primary/40"
      :class="modelValue ? 'bg-primary' : 'bg-secondary'"
    >
      <span
        class="inline-block h-5 w-5 rounded-full bg-white shadow-sm transition-transform duration-200"
        :class="modelValue ? 'translate-x-[25px]' : 'translate-x-[4px]'"
      />
    </span>
  </label>
</template>

<script setup>
import { computed, useId } from 'vue'

const props = defineProps({
  modelValue: {
    type: Boolean,
    required: true,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  id: {
    type: String,
    default: '',
  },
  label: {
    type: String,
    default: '',
  },
})

const emit = defineEmits(['update:modelValue'])

const generatedId = useId()
const switchId = computed(() => props.id || generatedId)

function handleChange(event) {
  emit('update:modelValue', event.target.checked)
}
</script>
