<template>
  <div
    v-if="item"
    class="fixed inset-0 z-70 flex items-center justify-center bg-dim p-6"
    role="dialog"
    aria-modal="true"
    aria-labelledby="info-dialog-title"
    tabindex="-1"
    @click.self="$emit('close')"
    @keydown.esc.stop.prevent="$emit('close')"
    @keydown.tab.prevent="closeButton?.focus()"
  >
    <div
      class="info-dialog-card w-full max-w-sm rounded-[28px] bg-surface-container-high p-6 shadow-xl"
    >
      <h2 id="info-dialog-title" class="text-title4 text-on-background">{{ item.title }}</h2>
      <p class="mt-3 whitespace-pre-line text-body2 text-on-surface-secondary">{{ item.text }}</p>
      <div class="mt-6 flex justify-end">
        <button
          ref="closeButton"
          class="primary-button rounded-full px-5 py-2 text-subtitle text-primary transition-colors hover:bg-primary/10"
          type="button"
          @click="$emit('close')"
        >
          {{ closeLabel }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { nextTick, ref, watch } from 'vue'

const props = defineProps({
  item: { type: Object, default: null },
  closeLabel: { type: String, default: 'Got it' },
})

defineEmits(['close'])
const closeButton = ref(null)
watch(
  () => props.item,
  async (item) => {
    if (item) {
      await nextTick()
      closeButton.value?.focus()
    }
  },
)
</script>
