package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.jetbrains.skia.Image as SkiaImage
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.Link
import top.yukonga.miuix.kmp.icon.symbol.Save
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme

fun decodeImage(bytes: ByteArray): ImageBitmap? = try {
    SkiaImage.makeFromEncoded(bytes).toComposeImageBitmap()
} catch (_: Throwable) {
    null
}

@Composable
fun HomeScreen(state: AppState, scrollBehavior: ScrollBehavior) {
    val scope = rememberCoroutineScope()
    LazyColumn(
        modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
        contentPadding = PaddingValues(bottom = 24.dp),
    ) {
        item { HomeBanner(state) }
        if (!state.hostReady) {
            item { HostUnavailable(state) }
        } else if (state.homeError) {
            item { HostUnavailable(state, state.t("homeLoadFailed")) }
        } else {
            item { SmallTitle(state.t("homeStatusTitle")) }
            item { StatusCard(state) }
            item { SmallTitle(state.t("deviceInfoTitle")) }
            item {
                PrefCard {
                    DeviceRow(state.t("infoVersionTitle"), state.device.version)
                    DeviceRow(state.t("infoDeviceTitle"), state.device.model)
                    DeviceRow(state.t("infoAndroidTitle"), state.device.android)
                    DeviceRow(state.t("infoChipsetTitle"), state.device.chipset)
                    DeviceRow(state.t("infoKernelTitle"), state.device.kernel)
                }
            }
            item {
                PrefCard {
                    BasicComponent(
                        title = state.t("homeSaveLog"),
                        summary = state.t("homeSaveLogDesc"),
                        startAction = {
                            Icon(MiuixIcons.Symbol.Save.toImageVector(), state.t("homeSaveLog"), tint = MiuixTheme.colorScheme.primary, modifier = Modifier.size(24.dp))
                        },
                        onClick = {
                            scope.launch(Dispatchers.Default) {
                                if (!state.hostReady) return@launch
                                val saved = runCatching { saveLog { _ -> } }.getOrDefault(false)
                                toast(state.t(if (saved) "toastSaved" else "toastFailed"))
                            }
                        },
                    )
                }
            }
        }
        item { SmallTitle(state.t("supportTitle")) }
        item {
            PrefCard {
                BasicComponent(
                    title = state.t("supportTitle"),
                    summary = state.t("supportDesc"),
                    startAction = { Icon(MiuixIcons.Symbol.Link.toImageVector(), state.t("supportTitle"), tint = MiuixTheme.colorScheme.primary, modifier = Modifier.size(24.dp)) },
                    onClick = { scope.launch { openSupport() } },
                )
            }
        }
        item { SmallTitle(state.t("setSectionDev")) }
        item {
            PrefCard {
                BasicComponent(title = state.t("devGithub"), summary = DEV_GITHUB_URL, startAction = { Icon(MiuixIcons.Symbol.Link.toImageVector(), state.t("devGithub"), tint = MiuixTheme.colorScheme.primary, modifier = Modifier.size(24.dp)) }, onClick = { scope.launch { openExternalLink(DEV_GITHUB_URL) } })
                BasicComponent(title = state.t("devTelegram"), summary = DEV_TELEGRAM_URL, startAction = { Icon(MiuixIcons.Symbol.Link.toImageVector(), state.t("devTelegram"), tint = MiuixTheme.colorScheme.primary, modifier = Modifier.size(24.dp)) }, onClick = { scope.launch { openExternalLink(DEV_TELEGRAM_URL) } })
            }
        }
    }
}

@Composable
private fun HomeBanner(state: AppState) {
    val bitmap = state.bannerBytes?.let(::decodeImage)
    val blurRadius = if (!state.blur) 0.dp else if (state.blurMode == "progressive") 12.dp else 24.dp
    Box(
        Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp).height(150.dp)
            .clip(RoundedCornerShape(16.dp)).background(MiuixTheme.colorScheme.surfaceContainer),
    ) {
        if (bitmap != null) {
            Image(bitmap, state.t("bannerDescription"), contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize().blur(blurRadius))
            if (state.blur) {
                Box(Modifier.fillMaxSize().background(MiuixTheme.colorScheme.surface.copy(alpha = 0.34f)))
            }
        } else {
            Text(state.t("bannerFallback"), Modifier.align(Alignment.Center), color = MiuixTheme.colorScheme.onSurfaceContainer, fontWeight = FontWeight.Medium)
        }
    }
}

@Composable
private fun StatusCard(state: AppState) {
    val (label, color) = when (state.status) {
        "active" -> state.t("statusActive") to Color(0xFF34C759)
        "balanced" -> state.t("statusBalanced") to Color(0xFFFF9F0A)
        else -> state.t("statusDisabled") to MiuixTheme.colorScheme.outline
    }
    PrefCard {
        Row(Modifier.fillMaxWidth().padding(16.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(10.dp).clip(CircleShape).background(color))
            Spacer(Modifier.width(10.dp))
            Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text(label, fontWeight = FontWeight.Medium)
                Text("${state.t("pidLabel")}: ${state.pid}", color = MiuixTheme.colorScheme.onSurfaceVariantSummary, fontSize = 13.sp)
            }
        }
    }
}
