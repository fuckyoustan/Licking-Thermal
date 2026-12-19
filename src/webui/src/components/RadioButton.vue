<template>
  <label
    class="inline-flex items-center gap-3"
    :class="disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer'"
  >
    <input
      :id="radioId"
      type="radio"
      class="peer sr-only"
      :name="name"
      :value="value"
      :checked="checked"
      :disabled="disabled"
      @change="handleChange"
    />
    <span
      class="flex h-[22px] w-[22px] shrink-0 items-center justify-center rounded-full border-2 transition-colors peer-focus-visible:ring-2 peer-focus-visible:ring-primary/40"
      :class="checked ? 'border-primary' : 'border-outline'"
    >
      <span v-if="checked" class="h-2.5 w-2.5 rounded-full bg-primary" />
    </span>
    <span v-if="label || $slots.default" class="text-body text-on-surface">
      <slot>{{ label }}</slot>
    </span>
  </label>
</template>

<script setup>
import { computed, useId } from 'vue'

const props = defineProps({
  id: {
    type: String,
    default: '',
  },
  name: {
    type: String,
    default: '',
  },
  value: {
    type: String,
    default: '',
  },
  modelValue: {
    type: String,
    default: '',
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  label: {
    type: String,
    default: '',
  },
})

const emit = defineEmits(['update:modelValue'])

const generatedId = useId()
const radioId = computed(() => props.id || generatedId)
const checked = computed(() => props.modelValue === props.value)

function handleChange() {
  if (props.disabled) return
  emit('update:modelValue', props.value)
}
</script>
