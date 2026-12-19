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
        <p class="text-body2 text-on-surface-secondary">{{ t('saveLogExporting') }}</p>
      </div>

      <div v-else-if="status === 'success'" class="flex flex-col items-center gap-3 py-2 text-center">
        <CheckCircle :size="48" class="text-primary" />
        <p class="text-body font-medium text-on-surface">{{ t('saveLogSuccess') }}</p>
        <code
          class="w-full break-all rounded-xl bg-surface-container px-4 py-3 text-caption text-on-surface-secondary"
        >{{ LOG_DESTINATION_PATH }}</code>
      </div>

      <div v-else-if="status === 'error'" class="flex flex-col items-center gap-3 py-2 text-center">
        <ErrorIcon :size="48" class="text-error" />
        <p class="text-body font-medium text-on-surface">{{ failureTitle }}</p>
        <p v-if="error" class="break-all text-footnote text-on-surface-secondary">{{ error }}</p>
      </div>
    </div>

    <template v-if="status === 'success' || status === 'error'" #actions>
      <button
        type="button"
        class="rounded-full px-5 py-2 text-subtitle text-primary transition-colors hover:bg-primary/10"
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
