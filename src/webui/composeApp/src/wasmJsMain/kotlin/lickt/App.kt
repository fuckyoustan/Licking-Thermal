package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import top.yukonga.miuix.kmp.basic.Icon
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.jetbrains.skia.Image
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.NavigationBar
import top.yukonga.miuix.kmp.basic.NavigationBarDisplayMode
import top.yukonga.miuix.kmp.basic.NavigationBarItem
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextButton
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.basic.TopAppBar
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.AppSettings
import top.yukonga.miuix.kmp.icon.symbol.HomeScreen
import top.yukonga.miuix.kmp.icon.symbol.Info
import top.yukonga.miuix.kmp.icon.symbol.Link
import top.yukonga.miuix.kmp.icon.symbol.Save
import top.yukonga.miuix.kmp.icon.symbol.Search
import top.yukonga.miuix.kmp.icon.symbol.Settings
import top.yukonga.miuix.kmp.overlay.OverlayDialog
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.ColorSchemeMode
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.theme.ThemeController

// ---------- I18n ----------

fun langNames(): List<Pair<String, String>> = listOf(
    "en" to "English",
    "id" to "Bahasa Indonesia",
    "ja" to "æ—¥æœ¬èªž",
    "jv" to "Basa Jawa",
)

fun tr(lang: String, key: String): String =
    LANGS[lang]?.get(key) ?: LANGS["en"]?.get(key) ?: key

// ---------- Decode helper ----------

fun decodeImage(bytes: ByteArray): ImageBitmap? = try {
    Image.makeFromEncoded(bytes).toComposeImageBitmap()
} catch (_: Throwable) {
    null
}

// ---------- App state ----------

class AppState(val scope: kotlinx.coroutines.CoroutineScope) {
    var lang by mutableStateOf(storeGet("licking_lang").ifEmpty { "en" })
    var monet by mutableStateOf(storeGet("licking_monet") == "1")
    var blur by mutableStateOf(storeGet("licking_blur") != "off")
    var blurMode by mutableStateOf(
        storeGet("licking_blur").takeIf { it == "gaussian" || it == "progressive" } ?: "gaussian",
    )
    var fullscreen by mutableStateOf(storeGet("licking_fullscreen") == "1")

    var monetSeed by mutableStateOf<String?>(null)
    var darkBySystem by mutableStateOf(false)

    var status by mutableStateOf("disabled")
    var pid by mutableStateOf("NULL")
    var device by mutableStateOf(DeviceInfo("Unknown", "Unknown", "Unknown", "Unknown", "Unknown"))

    var apps by mutableStateOf<List<AppEntry>>(emptyList())
    var appsLoading by mutableStateOf(false)
    var appsLoaded by mutableStateOf(false)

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

    fun t(key: String) = tr(lang, key)

    fun setLang(v: String) {
        lang = v
        storeSet("licking_lang", v)
    }

    fun setMonet(on: Boolean) {
        monet = on
        storeSet("licking_monet", if (on) "1" else "0")
        toast(if (on) t("toastMonetOn") else t("toastMonetOff"))
    }

    fun setBlur(enabled: Boolean, mode: String? = null) {
        blur = enabled
        mode?.let { blurMode = it }
        storeSet("licking_blur", if (enabled) blurMode else "off")
    }

    fun applyFullscreen(on: Boolean) {
        val ok = fullScreen(on)
        if (!ok && on) {
            fullscreen = false
            storeSet("licking_fullscreen", "0")
            toast(t("toastFullscreenUnsupported"))
        } else {
            fullscreen = on
            storeSet("licking_fullscreen", if (on) "1" else "0")
        }
    }

    fun loadHome() {
        scope.launch(Dispatchers.Default) {
            val d = loadHomeData()
            status = d.status
            pid = d.pid
            device = d.device
        }
    }

    fun loadGlobals() {
        scope.launch(Dispatchers.Default) {
            val cfg = readConfig()
            mode = when (cfg["MODE"]?.trim().orEmpty()) {
                "", "auto" -> "automatic"
                else -> "static"
            }
            hal = (cfg["HAL"]?.trim() ?: "0") == "1"
            aggHal = (cfg["AggHal"]?.trim() ?: "0") == "1"
            disablePanic = (cfg["DISABLE_PANIC"]?.trim() ?: "0") == "1"
            zone = (cfg["ZONE"]?.trim() ?: "1").ifEmpty { "1" }
            charge = (cfg["Charge"]?.trim() ?: "0") == "1"
            fastChargeSupported = checkFastChargeSupport()
        }
        scope.launch(Dispatchers.Default) {
            val p = fetchThermalPolicies()
            policies = p
            val cur = fetchCurrentPolicy()
            if (cur.isNotEmpty()) currentPolicy = cur
        }
    }

    fun loadApps() {
        if (appsLoading || appsLoaded) return
        appsLoading = true
        scope.launch(Dispatchers.Default) {
            val loaded = lickt.loadAppsCompat()
            apps = loaded
            appsLoading = false
            appsLoaded = true
        }
    }

    fun refreshBanner() {
        scope.launch(Dispatchers.Default) {
            bannerBytes = loadBannerBytes()
        }
    }

    fun editingEntry(): AppEntry? = editingPkg?.let { pkg -> apps.firstOrNull { it.packageName == pkg } }

    fun saveApps() {
        val snapshot = apps
        scope.launch(Dispatchers.Default) { saveAppConfigs(snapshot) }
    }
}

// ---------- Theme ----------

@Composable
fun AppTheme(state: AppState, content: @Composable () -> Unit) {
    val systemDark = isSystemInDarkTheme()
    LaunchedEffect(systemDark) { state.darkBySystem = systemDark }

    LaunchedEffect(Unit) {
        state.monetSeed = fetchMonetSeed()
        edgeToEdge()
        if (state.fullscreen) fullScreen(true)
    }

    val keyColor: Color = if (state.monet) {
        state.monetSeed?.let { hexToColor(it) } ?: Color(0xFF277AF7)
    } else {
        Color(0xFF277AF7)
    }
    val schemeMode = if (state.monet) {
        if (systemDark) ColorSchemeMode.MonetDark else ColorSchemeMode.MonetLight
    } else {
        if (systemDark) ColorSchemeMode.Dark else ColorSchemeMode.Light
    }
    val controller = remember(schemeMode, keyColor) { ThemeController(colorSchemeMode = schemeMode, keyColor = keyColor) }
    MiuixTheme(controller = controller, content = content)
}

// ---------- Root ----------

private const val PAGE_HOME = 0
private const val PAGE_APPS = 1
private const val PAGE_SETTINGS = 2

@Composable
fun App() {
    val scope = rememberCoroutineScope()
    val state = remember { AppState(scope) }

    LaunchedEffect(Unit) {
        state.loadHome()
        state.loadGlobals()
        scope.launch(Dispatchers.Default) { state.bannerBytes = loadBannerBytes() }
    }

    AppTheme(state) {
        var page by remember { mutableStateOf(PAGE_HOME) }
        val scrollBehavior = MiuixScrollBehavior()

        val title = when (page) {
            PAGE_HOME -> "Licking Thermal"
            PAGE_APPS -> state.t("navApps")
            else -> state.t("navSettings")
        }

        Scaffold(
            containerColor = MiuixTheme.colorScheme.background,
            topBar = {
                TopAppBar(title = title, scrollBehavior = scrollBehavior)
            },
            bottomBar = {
                NavigationBar(mode = NavigationBarDisplayMode.IconAndText) {
                    NavigationBarItem(
                        selected = page == PAGE_HOME,
                        onClick = { page = PAGE_HOME },
                        icon = MiuixIcons.Symbol.HomeScreen.toImageVector(),
                        label = state.t("navHome"),
                    )
                    NavigationBarItem(
                        selected = page == PAGE_APPS,
                        onClick = {
                            page = PAGE_APPS
                            state.loadApps()
                        },
                        icon = MiuixIcons.Symbol.AppSettings.toImageVector(),
                        label = state.t("navApps"),
                    )
                    NavigationBarItem(
                        selected = page == PAGE_SETTINGS,
                        onClick = { page = PAGE_SETTINGS },
                        icon = MiuixIcons.Symbol.Settings.toImageVector(),
                        label = state.t("navSettings"),
                    )
                }
            },
        ) { innerPadding ->
            Box(Modifier.fillMaxSize().padding(innerPadding)) {
                when (page) {
                    PAGE_HOME -> HomeScreen(state, scrollBehavior)
                    PAGE_APPS -> AppsScreen(state, scrollBehavior)
                    else -> SettingsScreen(state, scrollBehavior)
                }
            }
        }

        InfoDialog(state)
        val editing = state.editingEntry()
        if (editing != null) {
            AppSettingsDialog(state, editing)
        }
    }
}

// ---------- Shared components ----------

@Composable
fun PrefCard(content: @Composable () -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp),
        insideMargin = PaddingValues(0.dp),
        content = { Column(Modifier.fillMaxWidth()) { content() } },
    )
}

@Composable
fun InfoIcon(onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(32.dp)
            .clip(CircleShape)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = MiuixIcons.Symbol.Info.toImageVector(),
            contentDescription = "Info",
            tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
            modifier = Modifier.size(20.dp),
        )
    }
}

private data class InfoEntry(val titleKey: String, val textKey: String)

private val INFO_KEYS = mapOf(
    "aggressive" to InfoEntry("aggMode", "infoModals.aggressive.text"),
    "modeOptions" to InfoEntry("opMode", "infoModals.modeOptions.text"),
    "zonePolicy" to InfoEntry("thermPolicy", "infoModals.zonePolicy.text"),
    "thermalZone" to InfoEntry("thermZone", "infoModals.thermalZone.text"),
    "kernelPanic" to InfoEntry("disablePanic", "infoModals.kernelPanic.text"),
    "fastCharge" to InfoEntry("fastCharge", "infoModals.fastCharge.text"),
    "disableHal" to InfoEntry("disableHal", "infoModals.disableHal.text"),
)

@Composable
private fun InfoDialog(state: AppState) {
    val key = state.infoKey ?: return
    val entry = INFO_KEYS[key] ?: return
    OverlayDialog(
        show = true,
        title = state.t(entry.titleKey),
        summary = state.t(entry.textKey),
        onDismissRequest = { state.infoKey = null },
        content = {
            Row(horizontalArrangement = Arrangement.SpaceBetween) {
                TextButton(
                    text = state.t("btnGotIt"),
                    onClick = { state.infoKey = null },
                    modifier = Modifier.weight(1f),
                )
            }
        },
    )
}

// ---------- Home screen ----------

@Composable
fun HomeScreen(state: AppState, scrollBehavior: ScrollBehavior) {
    val scope = rememberCoroutineScope()
    LazyColumn(
        modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
        contentPadding = PaddingValues(bottom = 24.dp),
    ) {
        item { HomeBanner(state) }
        item { StatusCard(state) }
        item { SmallTitle(state.t("infoDeviceTitle")) }
        item { PrefCard { DeviceRows(state) } }
        item { SmallTitle(state.t("saveLogTitle")) }
        item {
            PrefCard {
                BasicComponent(
                    title = state.t("saveLogTitle"),
                    summary = state.t("saveLogDesc"),
                    startAction = {
                        Icon(
                            imageVector = MiuixIcons.Symbol.Save.toImageVector(),
                            contentDescription = null,
                            tint = MiuixTheme.colorScheme.primary,
                            modifier = Modifier.size(24.dp),
                        )
                    },
                    onClick = {
                        scope.launch {
                            val ok = saveLog { err -> toast("${state.t("toastLogSaveFailed")}: $err") }
                            if (ok) toast(state.t("toastLogSaved")) else toast(state.t("toastLogNotFound"))
                        }
                    },
                )
            }
        }
        item { SmallTitle(state.t("supportTitle")) }
        item {
            PrefCard {
                BasicComponent(
                    title = state.t("supportTitle"),
                    summary = state.t("supportDesc"),
                    startAction = {
                        Icon(
                            imageVector = MiuixIcons.Symbol.Link.toImageVector(),
                            contentDescription = null,
                            tint = MiuixTheme.colorScheme.primary,
                            modifier = Modifier.size(24.dp),
                        )
                    },
                    onClick = { scope.launch { openSupport() } },
                )
            }
        }
        item { SmallTitle(state.t("setSectionDev")) }
        item {
            PrefCard {
                Text(
                    text = state.t("devDescFull"),
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                )
                Row(Modifier.padding(start = 16.dp, bottom = 14.dp)) {
                    TextButton(
                        text = "GitHub",
                        onClick = { scope.launch { openExternalLink(DEV_GITHUB_URL) } },
                    )
                    Spacer(Modifier.width(12.dp))
                    TextButton(
                        text = "Telegram",
                        onClick = { scope.launch { openExternalLink(DEV_TELEGRAM_URL) } },
                    )
                }
            }
        }
    }
}

@Composable
private fun HomeBanner(state: AppState) {
    val bitmap = state.bannerBytes?.let { decodeImage(it) }
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 6.dp)
            .height(140.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(MiuixTheme.colorScheme.surfaceContainer),
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = "Banner",
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Text(
                text = "Licking Thermal",
                modifier = Modifier.align(Alignment.Center),
                color = MiuixTheme.colorScheme.onSurfaceContainer,
                fontWeight = FontWeight.Medium,
            )
        }
    }
}

@Composable
private fun StatusCard(state: AppState) {
    val statusLabel = when (state.status) {
        "active" -> state.t("statusActive")
        "balanced" -> state.t("statusBalanced")
        else -> state.t("statusDisabled")
    }
    PrefCard {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .size(10.dp)
                    .clip(CircleShape)
                    .background(
                        when (state.status) {
                            "active" -> Color(0xFF34C759)
                            "balanced" -> Color(0xFFFF9F0A)
                            else -> MiuixTheme.colorScheme.outline
                        },
                    ),
            )
            Spacer(Modifier.width(10.dp))
            Column {
                Text(text = statusLabel, fontWeight = FontWeight.Medium)
                Text(
                    text = "PID: ${state.pid}",
                    color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    fontSize = 13.sp,
                )
            }
        }
    }
}

@Composable
private fun DeviceRows(state: AppState) {
    val d = state.device
    DeviceRow(state.t("infoVersionTitle"), d.version)
    DeviceRow(state.t("infoDeviceTitle"), d.model)
    DeviceRow(state.t("infoAndroidTitle"), d.android)
    DeviceRow(state.t("infoChipsetTitle"), d.chipset)
    DeviceRow(state.t("infoKernelTitle"), d.kernel)
}

@Composable
private fun DeviceRow(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = label, color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
        Text(
            text = value,
            textAlign = TextAlign.End,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(start = 16.dp),
        )
    }
}

// ---------- Apps screen ----------

@Composable
fun AppsScreen(state: AppState, scrollBehavior: ScrollBehavior) {
    val fieldState: TextFieldState = rememberTextFieldState()
    val query = fieldState.text.toString()

    Column(Modifier.fillMaxSize()) {
        Box(Modifier.padding(horizontal = 12.dp, vertical = 6.dp)) {
            TextField(
                state = fieldState,
                modifier = Modifier.fillMaxWidth(),
                label = state.t("searchPlaceholder"),
                useLabelAsPlaceholder = true,
                lineLimits = TextFieldLineLimits.SingleLine,
                leadingIcon = {
                    Icon(
                        imageVector = MiuixIcons.Symbol.Search.toImageVector(),
                        contentDescription = null,
                        tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                },
            )
        }

        if (state.appsLoading && state.apps.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(state.t("loadingApps"), color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
            }
        } else {
            val q = query.lowercase()
            val filtered = state.apps.filter {
                q.isEmpty() || it.label.lowercase().contains(q) || it.packageName.lowercase().contains(q)
            }
            if (filtered.isEmpty()) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    Text(state.t("noApps"), color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
                }
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
                    contentPadding = PaddingValues(top = 4.dp, bottom = 24.dp),
                ) {
                    items(filtered, key = { it.packageName }) { entry ->
                        AppRow(state, entry)
                    }
                }
            }
        }
    }
}

@Composable
private fun AppRow(state: AppState, entry: AppEntry) {
    val iconB64 = remember(entry.packageName) { mutableStateOf<String?>(null) }
    LaunchedEffect(entry.packageName) {
        val b64 = loadIcon(entry.packageName)
        iconB64.value = b64.ifEmpty { null }
    }
    val bitmap = iconB64.value?.let { b64 -> decodeBase64(b64)?.let { decodeImage(it) } }

    BasicComponent(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 3.dp),
        title = entry.label,
        summary = entry.packageName,
        startAction = { AppAvatar(entry.label, bitmap) },
        endActions = {
            if (entry.active) {
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .background(MiuixTheme.colorScheme.primary.copy(alpha = 0.16f))
                        .padding(horizontal = 10.dp, vertical = 3.dp),
                ) {
                    Text(
                        text = "ENABLED",
                        fontSize = 10.sp,
                        color = MiuixTheme.colorScheme.primary,
                        fontWeight = FontWeight.Medium,
                    )
                }
            }
        },
        onClick = { state.editingPkg = entry.packageName },
    )
}

@Composable
private fun AppAvatar(label: String, bitmap: ImageBitmap?) {
    Box(
        modifier = Modifier
            .size(40.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(MiuixTheme.colorScheme.surfaceContainerHigh),
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Text(
                text = label.take(1).uppercase(),
                color = MiuixTheme.colorScheme.primary,
                fontWeight = FontWeight.Bold,
            )
        }
    }
}

// ---------- Per-app settings dialog ----------

@Composable
fun AppSettingsDialog(state: AppState, entry: AppEntry) {
    val conf = entry.conf
    val zoneLabels = listOf(
        "1" to "Kill Thermal Zone",
        "0" to "Spoof to 30Â°C",
    )
    val zoneLabelList = listOf(state.t("thermZone") + ": " + zoneLabels[0].second, zoneLabels[1].second)
    val zoneIndex = if (conf.zone == "0") 1 else 0

    OverlayDialog(
        show = true,
        title = entry.label,
        summary = entry.packageName,
        onDismissRequest = { state.editingPkg = null },
        content = {
            Column {
                SwitchPreference(
                    checked = entry.active,
                    onCheckedChange = { on ->
                        state.apps = state.apps.map {
                            if (it.packageName == entry.packageName) it.copy(active = on) else it
                        }
                        state.saveApps()
                        toast(if (on) state.t("toastAppEnabled") else state.t("toastAppDisabled"))
                    },
                    title = state.t("asEnableTweaks"),
                )
                SwitchPreference(
                    checked = conf.isCustomized,
                    onCheckedChange = { on ->
                        conf.isCustomized = on
                        state.apps = state.apps.toList()
                        state.saveApps()
                        toast(if (on) state.t("toastCustomUnlocked") else state.t("toastGlobalSettings"))
                    },
                    title = state.t("asCustomConfig"),
                    summary = state.t("asCustomConfigDesc"),
                )
                val enabled = conf.isCustomized
                SwitchPreference(
                    checked = conf.agg,
                    onCheckedChange = { on ->
                        conf.agg = on
                        conf.isCustomized = true
                        state.apps = state.apps.toList()
                        state.saveApps()
                        toast("${state.t("aggMode")} ${if (on) "ON" else "OFF"}")
                    },
                    title = state.t("aggMode"),
                    summary = state.t("asAggModeDesc"),
                    enabled = enabled,
                )
                if (conf.agg) {
                    SwitchPreference(
                        checked = conf.aggHal,
                        onCheckedChange = { on ->
                            conf.aggHal = on
                            conf.isCustomized = true
                            state.apps = state.apps.toList()
                            state.saveApps()
                            toast(state.t("toastSaved"))
                        },
                        title = state.t("disableHal"),
                        summary = state.t("asDisableHalDesc"),
                        enabled = enabled,
                    )
                }
                OverlayDropdownPreference(
                    title = state.t("thermZone"),
                    summary = state.t("asZoneDesc"),
                    items = zoneLabelList,
                    selectedIndex = zoneIndex,
                    onSelectedIndexChange = { idx ->
                        val value = if (idx == 1) "0" else "1"
                        conf.zone = value
                        conf.isCustomized = true
                        state.apps = state.apps.toList()
                        state.saveApps()
                        toast("Thermal Zone: " + zoneLabels[idx].second)
                    },
                    enabled = enabled,
                )
                if (conf.zone != "1") {
                    val policyIndex = state.policies.indexOf(conf.policy).coerceAtLeast(0)
                    OverlayDropdownPreference(
                        title = state.t("thermPolicy"),
                        summary = state.t("asPolicyDesc"),
                        items = state.policies,
                        selectedIndex = policyIndex,
                        onSelectedIndexChange = { idx ->
                            val value = state.policies.getOrNull(idx) ?: return@OverlayDropdownPreference
                            conf.policy = value
                            conf.isCustomized = true
                            state.apps = state.apps.toList()
                            state.saveApps()
                            toast("${state.t("toastPolicyUpdated")} $value")
                        },
                        enabled = enabled,
                    )
                }
            }
        },
    )
}
