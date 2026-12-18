package lickt

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.TopAppBar
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.AppSettings
import top.yukonga.miuix.kmp.icon.symbol.HomeScreen
import top.yukonga.miuix.kmp.icon.symbol.Settings
import top.yukonga.miuix.kmp.glass.glassDialogSurface
import top.yukonga.miuix.kmp.glass.GlassTopAppBar
import top.yukonga.miuix.kmp.glass.glassPanel
import top.yukonga.miuix.kmp.material.GlassShape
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
        val editingEntry = state.editingEntry()
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.TopCenter) {
            Box(
                Modifier.fillMaxSize()
                    .background(MiuixTheme.colorScheme.background),
            )
            Scaffold(
                modifier = Modifier.fillMaxSize().widthIn(max = 620.dp),
                containerColor = if (state.blur) Color.Transparent else MiuixTheme.colorScheme.background,
                topBar = {
                    if (editingEntry == null) {
                        if (state.blur) {
                            GlassTopAppBar(
                                title = "Licking Thermal",
                                scrollBehavior = scrollBehavior,
                                backdrop = backdrop,
                                progressiveBlur = state.blurMode == "progressive",
                            )
                        } else {
                            TopAppBar(title = "Licking Thermal", scrollBehavior = scrollBehavior)
                        }
                    }
                },
                bottomBar = {
                    if (editingEntry == null) {
                        Box(
                            Modifier.fillMaxWidth().padding(bottom = 36.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            FloatingNavigation(
                                page = page,
                                state = state,
                                backdrop = backdrop,
                                onSelect = { selected ->
                                    page = selected
                                    if (selected == PAGE_APPS) state.loadApps()
                                },
                            )
                        }
                    }
                },
            ) { innerPadding ->
                Box(Modifier.fillMaxSize().padding(innerPadding)) {
                    if (editingEntry != null) {
                        AppSettingsScreen(state, editingEntry, backdrop)
                    } else {
                        when (page) {
                            PAGE_HOME -> HomeScreen(state, scrollBehavior, backdrop)
                            PAGE_APPS -> AppsScreen(state, scrollBehavior, backdrop)
                            else -> SettingsScreen(state, scrollBehavior, backdrop)
                        }
                    }
                    InfoDialog(state, backdrop)
                }
            }
        }
    }
}

@Composable
private fun FloatingNavigation(
    page: Int,
    state: AppState,
    backdrop: top.yukonga.miuix.kmp.blur.Backdrop,
    onSelect: (Int) -> Unit,
) {
    val shape = RoundedCornerShape(28.dp)
    Row(
        Modifier
            .clip(shape)
            .then(
                if (state.blur) {
                    Modifier.glassPanel(
                        backdrop = backdrop,
                        shape = GlassShape(28.dp),
                        fallback = Modifier.background(MiuixTheme.colorScheme.surfaceContainer),
                    )
                } else {
                    Modifier.background(MiuixTheme.colorScheme.surfaceContainer)
                },
            )
            .padding(horizontal = 12.dp, vertical = 2.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val items = listOf(
            Triple(PAGE_HOME, MiuixIcons.Symbol.HomeScreen.toImageVector(), state.t("navHome")),
            Triple(PAGE_APPS, MiuixIcons.Symbol.AppSettings.toImageVector(), state.t("navApps")),
            Triple(PAGE_SETTINGS, MiuixIcons.Symbol.Settings.toImageVector(), state.t("navSettings")),
        )
        items.forEach { (destination, icon, label) ->
            Box(
                Modifier.size(48.dp)
                    .clip(RoundedCornerShape(24.dp))
                    .semantics {
                        contentDescription = label
                        role = Role.Tab
                        selected = page == destination
                    }
                    .clickable { onSelect(destination) },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    tint = if (page == destination) MiuixTheme.colorScheme.primary else MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    modifier = Modifier.size(28.dp),
                )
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
