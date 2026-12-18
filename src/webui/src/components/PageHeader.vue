<template>
  <header class="page-header">
    <button v-if="back" class="back-button" type="button" @click="goBack" :aria-label="$t('back')">
      <span aria-hidden="true">←</span>
    </button>
    <h1>{{ title }}</h1>
    <slot />
  </header>
</template>

<script setup>
import { useRouter } from 'vue-router'

const props = defineProps({ title: { type: String, required: true }, back: { type: Boolean, default: false } })
const router = useRouter()

function goBack() {
  if (window.history.length > 1) router.back()
  else router.push('/apps')
}
</script>
