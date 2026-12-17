package lickt

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

class AppState(val scope: CoroutineScope) {
    var lang by mutableStateOf(storeGet("licking_lang").ifEmpty { "en" })
    var monet by mutableStateOf(storeGet("licking_monet") == "1")
    private val storedBlur = storeGet("licking_blur")
    var blur by mutableStateOf(storedBlur == "gaussian" || storedBlur == "progressive")
    var blurMode by mutableStateOf(storedBlur.takeIf { it == "gaussian" || it == "progressive" } ?: "gaussian")
    var fullscreen by mutableStateOf(storeGet("licking_fullscreen") == "1")
    var monetSeed by mutableStateOf<String?>(null)
    var darkBySystem by mutableStateOf(false)
    var hostReady by mutableStateOf(hostAvailable())
    var homeLoading by mutableStateOf(false)
    var homeError by mutableStateOf(false)
    var appsLoading by mutableStateOf(false)
    var appsLoaded by mutableStateOf(false)
    var appsError by mutableStateOf(false)
    var bannerLoading by mutableStateOf(true)

    var status by mutableStateOf("disabled")
    var pid by mutableStateOf("NULL")
    var device by mutableStateOf(DeviceInfo("Unknown", "Unknown", "Unknown", "Unknown", "Unknown"))
    var apps by mutableStateOf<List<AppEntry>>(emptyList())
    var policies by mutableStateOf(listOf("stepwise", "userspace", "power_allocator"))
    var currentPolicy by mutableStateOf("stepwise")
    var mode by mutableStateOf("automatic")
    var hal by mutableStateOf(false)
    var aggHal by mutableStateOf(false)
    var disablePanic by mutableStateOf(false)
    var zone by mutableStateOf("1")
    var charge by mutableStateOf(false)
    var fastChargeSupported by mutableStateOf(false)
    var bannerBytes by mutableStateOf<ByteArray?>(null)
    var infoKey by mutableStateOf<String?>(null)
    var editingPkg by mutableStateOf<String?>(null)
    var writeError by mutableStateOf(false)

    fun t(key: String): String = tr(lang, key)

    fun setLang(value: String) {
        lang = value
        storeSet("licking_lang", value)
    }

    fun setMonet(enabled: Boolean) {
        monet = enabled
        storeSet("licking_monet", if (enabled) "1" else "0")
        toast(t(if (enabled) "toastMonetOn" else "toastMonetOff"))
    }

    fun setBlur(enabled: Boolean, mode: String? = null) {
        if (mode != null && mode in listOf("gaussian", "progressive")) blurMode = mode
        blur = enabled
        storeSet("licking_blur", if (enabled) blurMode else "off")
    }

    fun applyFullscreen(enabled: Boolean) {
        if (!hostReady) return reportWriteFailure()
        val unavailableDisable = !enabled && !fullscreenSupported()
        if (unavailableDisable || runCatching { fullScreen(enabled) }.getOrDefault(false)) {
            fullscreen = enabled
            storeSet("licking_fullscreen", if (enabled) "1" else "0")
        } else {
            toast(t("toastFullscreenUnsupported"))
        }
    }

    fun loadHome() {
        if (!hostReady) return
        homeLoading = true
        scope.launch(Dispatchers.Default) {
            try {
                val data = loadHomeData()
                status = data.status
                pid = data.pid
                device = data.device
                homeError = false
            } catch (_: Throwable) {
                homeError = true
            } finally {
                homeLoading = false
            }
        }
    }

    fun loadGlobals() {
        if (!hostReady) return
        scope.launch(Dispatchers.Default) {
            runCatching { readConfig() }.onSuccess { cfg ->
                mode = if (cfg["MODE"]?.trim().orEmpty() in listOf("", "auto")) "automatic" else "static"
                hal = cfg["HAL"]?.trim() == "1"
                aggHal = cfg["AggHal"]?.trim() == "1"
                disablePanic = cfg["DISABLE_PANIC"]?.trim() == "1"
                zone = cfg["ZONE"]?.trim().orEmpty().ifEmpty { "1" }
                charge = cfg["Charge"]?.trim() == "1"
            }
            fastChargeSupported = runCatching { checkFastChargeSupport() }.getOrDefault(false)
            policies = runCatching { fetchThermalPolicies() }.getOrDefault(policies)
            currentPolicy = runCatching { fetchCurrentPolicy() }.getOrDefault(currentPolicy)
        }
    }

    fun loadApps() {
        if (!hostReady || appsLoading || appsLoaded) return
        appsLoading = true
        scope.launch(Dispatchers.Default) {
            try {
                apps = loadAppsCompat()
                appsLoaded = true
                appsError = false
            } catch (_: Throwable) {
                appsError = true
            } finally {
                appsLoading = false
            }
        }
    }

    fun refreshBanner() {
        if (!hostReady) return
        bannerLoading = true
        scope.launch(Dispatchers.Default) {
            bannerBytes = runCatching { loadBannerBytes() }.getOrNull()
            bannerLoading = false
        }
    }

    fun editingEntry(): AppEntry? = editingPkg?.let { pkg -> apps.firstOrNull { it.packageName == pkg } }

    fun reportWriteFailure() {
        writeError = true
        toast(t("toastFailed"))
    }

    fun saveApps(snapshot: List<AppEntry> = apps, onSuccess: () -> Unit = {}) {
        if (!hostReady) return reportWriteFailure()
        scope.launch(Dispatchers.Default) {
            if (runCatching { saveAppConfigs(snapshot) }.getOrDefault(false)) onSuccess() else reportWriteFailure()
        }
    }

    fun setGlobal(key: String, value: String, commit: () -> Unit) {
        if (!hostReady) return reportWriteFailure()
        scope.launch(Dispatchers.Default) {
            if (runCatching { setConfigValue(key, value) }.getOrDefault(false)) {
                commit()
                toast(t("toastSaved"))
            } else reportWriteFailure()
        }
    }

    fun applyGlobalPolicy(value: String) {
        if (!hostReady) return reportWriteFailure()
        scope.launch(Dispatchers.Default) {
            if (runCatching { applyPolicy(value) }.getOrDefault(false)) {
                currentPolicy = value
                toast("${t("toastPolicyUpdated")} $value")
            } else reportWriteFailure()
        }
    }
}

fun langNames(): List<Pair<String, String>> = listOf(
    "en" to "English",
    "id" to "Bahasa Indonesia",
    "ja" to "日本語",
    "jv" to "Basa Jawa",
)

fun tr(lang: String, key: String): String = LANGS[lang]?.get(key) ?: LANGS["en"]?.get(key) ?: key
