import { onActivated, ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

const BOTTOM_THRESHOLD = 4

export function useScrollRetention() {
  const scrollContainer = ref(null)
  const savedScrollTop = ref(0)
  const wasAtBottom = ref(false)
  const preFocusScrollTop = ref(0)

  function saveScrollPosition() {
    const element = scrollContainer.value
    if (!element) return
    savedScrollTop.value = element.scrollTop
    wasAtBottom.value =
      element.scrollHeight - element.scrollTop - element.clientHeight <= BOTTOM_THRESHOLD
  }

  function restoreSavedScrollPosition() {
    const element = scrollContainer.value
    if (!element) return
    element.scrollTop = wasAtBottom.value
      ? element.scrollHeight - element.clientHeight
      : savedScrollTop.value
  }

  function captureScrollPosition() {
    preFocusScrollTop.value = scrollContainer.value?.scrollTop ?? 0
  }

  function restoreScrollPosition() {
    const element = scrollContainer.value
    if (element && element.scrollTop !== preFocusScrollTop.value) {
      element.scrollTop = preFocusScrollTop.value
    }
  }

  onBeforeRouteLeave(saveScrollPosition)
  onActivated(restoreSavedScrollPosition)

  return {
    scrollContainer,
    saveScrollPosition,
    restoreSavedScrollPosition,
    captureScrollPosition,
    restoreScrollPosition,
  }
}