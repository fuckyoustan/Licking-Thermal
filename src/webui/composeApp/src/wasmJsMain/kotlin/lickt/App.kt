package lickt

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.LayerBackdrop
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
import top.yukonga.miuix.kmp.glass.GlassNavigationBar
import top.yukonga.miuix.kmp.glass.GlassNavigationItem
import top.yukonga.miuix.kmp.glass.GlassTopAppBar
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
        Box(Modifier.fillMaxSize()) {
            GlassBackdrop(state, backdrop)
            Scaffold(
                containerColor = if (state.blur) Color.Transparent else MiuixTheme.colorScheme.background,
                topBar = {
                    if (state.blur) {
                        GlassTopAppBar(
                            title = title,
                            scrollBehavior = scrollBehavior,
                            backdrop = backdrop,
                            progressiveBlur = state.blurMode == "progressive",
                        )
                    } else {
                        TopAppBar(title = title, scrollBehavior = scrollBehavior)
                    }
                },
                bottomBar = {
                    if (state.blur) {
                        GlassNavigationBar(
                            items = listOf(
                                GlassNavigationItem(MiuixIcons.Symbol.HomeScreen.toImageVector(), state.t("navHome")),
                                GlassNavigationItem(MiuixIcons.Symbol.AppSettings.toImageVector(), state.t("navApps")),
                                GlassNavigationItem(MiuixIcons.Symbol.Settings.toImageVector(), state.t("navSettings")),
                            ),
                            selectedIndex = page,
                            onSelect = { selected ->
                                page = selected
                                if (selected == PAGE_APPS) state.loadApps()
                            },
                            backdrop = backdrop,
                            modifier = Modifier.padding(horizontal = 24.dp),
                        )
                    } else {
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
                    }
                },
            ) { innerPadding ->
                Box(Modifier.fillMaxSize().padding(innerPadding)) {
                    when (page) {
                        PAGE_HOME -> HomeScreen(state, scrollBehavior, backdrop)
                        PAGE_APPS -> AppsScreen(state, scrollBehavior, backdrop)
                        else -> SettingsScreen(state, scrollBehavior, backdrop)
                    }
                    InfoDialog(state, backdrop)
                    state.editingEntry()?.let { AppSettingsDialog(state, it, backdrop) }
                }
            }
        }
    }
}

// Only this background is recorded; every glass consumer is a sibling outside it.
@Composable
private fun GlassBackdrop(state: AppState, backdrop: LayerBackdrop) {
    val wallpaper = remember(state.bannerBytes) { state.bannerBytes?.let(::decodeImage) }
    val colors = MiuixTheme.colorScheme
    Box(Modifier.fillMaxSize().layerBackdrop(backdrop).background(colors.background)) {
        if (state.blur) {
            if (wallpaper != null) {
                Image(
                    bitmap = wallpaper,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.fillMaxSize().blur(if (state.blurMode == "progressive") 16.dp else 28.dp),
                )
            } else {
                Canvas(Modifier.fillMaxSize()) {
                    val center = Offset(size.width * 0.18f, size.height * 0.22f)
                    val radius = size.minDimension * 0.9f
                    drawCircle(
                        brush = Brush.radialGradient(listOf(colors.primary.copy(alpha = 0.64f), Color.Transparent), center, radius),
                        radius = radius,
                        center = center,
                    )
                    val lowerCenter = Offset(size.width * 0.92f, size.height * 0.8f)
                    drawCircle(
                        brush = Brush.radialGradient(listOf(colors.primary.copy(alpha = 0.4f), Color.Transparent), lowerCenter, radius),
                        radius = radius,
                        center = lowerCenter,
                    )
                }
            }
            Box(Modifier.fillMaxSize().background(colors.background.copy(alpha = 0.54f)))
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
