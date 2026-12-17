package lickt

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.NavigationBar
import top.yukonga.miuix.kmp.basic.NavigationBarDisplayMode
import top.yukonga.miuix.kmp.basic.NavigationBarItem
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.TopAppBar
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.AppSettings
import top.yukonga.miuix.kmp.icon.symbol.HomeScreen
import top.yukonga.miuix.kmp.icon.symbol.Settings
import top.yukonga.miuix.kmp.glass.glassDialogSurface
import top.yukonga.miuix.kmp.overlay.OverlayDialog
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme

private const val PAGE_HOME = 0
private const val PAGE_APPS = 1
private const val PAGE_SETTINGS = 2

@Composable
fun App() {
    val scope = rememberCoroutineScope()
    val state = remember { AppState(scope) }
    val backdrop = rememberLayerBackdrop()
    LaunchedEffect(Unit) {
        state.loadHome()
        state.loadGlobals()
        state.refreshBanner()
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
            topBar = { TopAppBar(title = title, scrollBehavior = scrollBehavior) },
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
                        onClick = { page = PAGE_APPS; state.loadApps() },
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
                Box(Modifier.fillMaxSize().layerBackdrop(backdrop)) {
                    when (page) {
                        PAGE_HOME -> HomeScreen(state, scrollBehavior)
                        PAGE_APPS -> AppsScreen(state, scrollBehavior)
                        else -> SettingsScreen(state, scrollBehavior)
                    }
                }
                InfoDialog(state, backdrop)
                state.editingEntry()?.let { AppSettingsDialog(state, it, backdrop) }
            }
        }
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
private fun InfoDialog(state: AppState, backdrop: top.yukonga.miuix.kmp.blur.Backdrop) {
    val key = state.infoKey ?: return
    val entry = INFO_KEYS[key] ?: return
    OverlayDialog(
        show = true,
        title = state.t(entry.titleKey),
        summary = state.t(entry.textKey),
        onDismissRequest = { state.infoKey = null },
        surface = if (state.blur) glassDialogSurface(backdrop = backdrop) else null,
        content = {
            androidx.compose.foundation.layout.Row {
                top.yukonga.miuix.kmp.basic.TextButton(
                    text = state.t("btnGotIt"),
                    onClick = { state.infoKey = null },
                )
            }
        },
    )
}
