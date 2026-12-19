<template>
  <button
    type="button"
    class="flex w-full items-center gap-3 px-4 py-3 text-left text-body text-on-surface transition-colors hover:bg-on-surface/5 active:bg-on-surface/10"
    @click="handleClick"
  >
    <span v-if="$slots.icon" class="shrink-0 text-on-surface-secondary">
      <slot name="icon"></slot>
    </span>

    <span class="min-w-0 flex-1 truncate font-medium">
      <slot></slot>
    </span>
  </button>
</template>

<script setup>
const props = defineProps({
  action: {
    type: Function,
    default: null,
  },
})

const emit = defineEmits(['click'])

function handleClick(event) {
  if (props.action) props.action()
  emit('click', event)
}
</script>
