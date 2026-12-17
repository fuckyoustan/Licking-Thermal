package lickt

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import top.yukonga.miuix.kmp.theme.ColorSchemeMode
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.theme.ThemeController

@Composable
fun AppTheme(state: AppState, content: @Composable () -> Unit) {
    val systemDark = isSystemInDarkTheme()
    LaunchedEffect(systemDark) { state.darkBySystem = systemDark }
    LaunchedEffect(Unit) {
        state.monetSeed = fetchMonetSeed()
        edgeToEdge()
        if (state.fullscreen && state.hostReady) fullScreen(true)
    }
    val keyColor = if (state.monet) state.monetSeed?.let(::hexToColor) ?: Color(0xFF277AF7) else Color(0xFF277AF7)
    val schemeMode = when {
        state.monet && systemDark -> ColorSchemeMode.MonetDark
        state.monet -> ColorSchemeMode.MonetLight
        systemDark -> ColorSchemeMode.Dark
        else -> ColorSchemeMode.Light
    }
    val controller = remember(schemeMode, keyColor) { ThemeController(colorSchemeMode = schemeMode, keyColor = keyColor) }
    MiuixTheme(controller = controller, content = content)
}
