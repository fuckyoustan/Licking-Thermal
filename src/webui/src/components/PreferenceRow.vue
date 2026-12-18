<template>
  <div class="preference-row" :data-setting="setting">
    <div class="preference-copy">
      <div class="preference-title-line">
        <span class="preference-title">{{ label }}</span>
        <button
          v-if="info"
          class="info-button"
          type="button"
          :aria-label="`${label} information`"
          @click="$emit('info', info)"
        >
          ⓘ
        </button>
      </div>
      <span v-if="summary" class="preference-summary">{{ summary }}</span>
    </div>
    <div class="preference-control"><slot /></div>
  </div>
</template>

<script setup>
defineProps({
  label: { type: String, required: true },
  summary: { type: String, default: '' },
  info: { type: String, default: '' },
  setting: { type: String, default: '' },
})

defineEmits(['info'])
</script>
