<template>
  <div
    v-if="item"
    class="info-dialog-overlay"
    role="dialog"
    aria-modal="true"
    aria-labelledby="info-dialog-title"
    tabindex="-1"
    @click.self="$emit('close')"
    @keydown.esc.stop.prevent="$emit('close')"
    @keydown.tab.prevent="closeButton?.focus()"
  >
    <div class="info-dialog-card">
      <h2 id="info-dialog-title">{{ item.title }}</h2>
      <p>{{ item.text }}</p>
      <button ref="closeButton" class="primary-button" type="button" @click="$emit('close')">
        {{ closeLabel }}
      </button>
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
watch(() => props.item, async (item) => {
  if (item) {
    await nextTick()
    closeButton.value?.focus()
  }
})
</script>
