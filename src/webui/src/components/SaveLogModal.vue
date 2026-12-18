<template>
  <Modal
    :open="open"
    :title="t('saveLogTitle')"
    labelled-by="save-log-title"
    :close-on-outside-click="false"
    @close="emit('close')"
  >
    <div class="px-4 pb-2">
      <div v-if="status === 'loading'" class="flex flex-col items-center gap-3 py-4 text-center">
        <LoadingSpinner :size="40" class="text-primary" />
        <p class="text-sm text-on-surface-variant">{{ t('saveLogExporting') }}</p>
      </div>

      <div v-else-if="status === 'success'" class="flex flex-col items-center gap-3 py-2 text-center">
        <CheckCircle :size="48" class="text-primary" />
        <p class="text-sm font-medium text-on-surface">{{ t('saveLogSuccess') }}</p>
        <code class="text-xs break-all text-on-surface-variant bg-surface-container-low px-4 py-3 rounded-xl w-full">{{
          LOG_DESTINATION_PATH
        }}</code>
      </div>

      <div v-else-if="status === 'error'" class="flex flex-col items-center gap-3 py-2 text-center">
        <ErrorIcon :size="48" class="text-error" />
        <p class="text-sm font-medium text-on-surface">{{ failureTitle }}</p>
        <p v-if="error" class="text-xs break-all text-on-surface-variant">{{ error }}</p>
      </div>
    </div>

    <template v-if="status === 'success' || status === 'error'" #actions>
      <button
        type="button"
        class="px-4 py-2 text-sm font-medium text-primary hover:bg-primary/10 rounded-full transition-colors"
        @click="emit('close')"
      >
        {{ t('btnClose') }}
      </button>
    </template>
  </Modal>
</template>

<script setup>
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import Modal from './Modal.vue'
import LoadingSpinner from './LoadingSpinner.vue'
import CheckCircle from './icons/CheckCircle.vue'
import ErrorIcon from './icons/Error.vue'
import { useSaveLog } from '../composables/useSaveLog.js'
import { LOG_DESTINATION_PATH } from '../services/thermalRepository.js'

const props = defineProps({
  open: Boolean,
})

const emit = defineEmits(['close'])

const { t } = useI18n()
const { status, error, run, reset } = useSaveLog()

const failureTitle = computed(() =>
  error.value === 'Log file not found' ? t('toastLogNotFound') : t('toastLogSaveFailed'),
)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    reset()
    run()
  },
  { immediate: true },
)
</script>
