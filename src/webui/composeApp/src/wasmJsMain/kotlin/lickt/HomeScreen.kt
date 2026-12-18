package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.jetbrains.skia.Image as SkiaImage
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.theme.MiuixTheme

fun decodeImage(bytes: ByteArray): ImageBitmap? = try {
    SkiaImage.makeFromEncoded(bytes).toComposeImageBitmap()
} catch (_: Throwable) {
    null
}

@Composable
fun HomeScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop? = null) {
    val scope = rememberCoroutineScope()
    LazyColumn(
        modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
        contentPadding = PaddingValues(bottom = 20.dp),
    ) {
        item {
            Text(
                text = "Licking Thermal",
                modifier = Modifier.fillMaxWidth().padding(start = 16.dp, top = 8.dp, bottom = 10.dp),
                color = MiuixTheme.colorScheme.onSurface,
                fontSize = 32.sp,
                fontWeight = FontWeight.Normal,
            )
        }
        item { HomeBanner(state) }
        if (!state.hostReady) {
            item { HostUnavailable(state, backdrop = backdrop, glassEnabled = state.blur) }
        } else if (state.homeError) {
            item { HostUnavailable(state, state.t("homeLoadFailed"), backdrop, state.blur) }
        } else if (state.homeLoading) {
            item {
                PrefCard(backdrop, state.blur) {
                    Text(
                        text = state.t("loadingDeviceInfo"),
                        modifier = Modifier.fillMaxWidth().padding(20.dp),
                        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                }
            }
        } else {
            item {
                PrefCard(backdrop, state.blur) {
                    DeviceRow(state.t("infoVersionTitle"), state.device.version)
                    DeviceRow(state.t("infoDeviceTitle"), state.device.model)
                    DeviceRow(state.t("infoAndroidTitle"), state.device.android)
                    DeviceRow(state.t("infoChipsetTitle"), state.device.chipset)
                    DeviceRow(state.t("infoKernelTitle"), state.device.kernel)
                }
            }
            item {
                PrefCard(backdrop, state.blur) {
                    BasicComponent(
                        title = state.t("saveLogTitle"),
                        summary = state.t("saveLogDesc"),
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
        item {
            PrefCard(backdrop, state.blur) {
                BasicComponent(
                    title = state.t("supportTitle"),
                    summary = state.t("supportDesc"),
                    onClick = { scope.launch { openSupport() } },
                )
            }
        }
    }
}

@Composable
private fun HomeBanner(state: AppState) {
    val bitmap = remember(state.bannerBytes) { state.bannerBytes?.let(::decodeImage) }
    val dataReady = state.hostReady && !state.homeLoading && !state.homeError
    val (status, statusColor) = when {
        !state.hostReady -> state.t("hostUnavailable") to MiuixTheme.colorScheme.primary
        state.homeLoading -> state.t("loadingDeviceInfo") to MiuixTheme.colorScheme.primary
        state.homeError -> state.t("homeLoadFailed") to MiuixTheme.colorScheme.primary
        state.status == "active" -> state.t("statusActive") to Color(0xFF34C759)
        state.status == "balanced" -> state.t("statusBalanced") to Color(0xFFFF9F0A)
        else -> state.t("statusDisabled") to MiuixTheme.colorScheme.onSurfaceVariantSummary
    }
    Box(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp).height(150.dp)
            .clip(RoundedCornerShape(16.dp)).background(MiuixTheme.colorScheme.surfaceContainer),
    ) {
        if (bitmap != null) {
            Image(bitmap, state.t("bannerDescription"), contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
        } else {
            Box(Modifier.fillMaxSize().background(MiuixTheme.colorScheme.surfaceContainer))
            Text(state.t("bannerFallback"), Modifier.align(Alignment.Center), color = MiuixTheme.colorScheme.onSurfaceContainer, fontWeight = FontWeight.Medium)
        }
        Text(
            text = status,
            color = statusColor,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.align(Alignment.TopStart).padding(12.dp)
                .widthIn(max = 130.dp)
                .clip(RoundedCornerShape(999.dp)).background(Color.Black.copy(alpha = 0.48f))
                .padding(horizontal = 12.dp, vertical = 5.dp),
        )
        if (dataReady) {
            Text(
                text = "${state.t("pidLabel")}: ${state.pid}",
                modifier = Modifier.align(Alignment.TopEnd).padding(12.dp)
                    .widthIn(max = 130.dp)
                    .clip(RoundedCornerShape(999.dp)).background(Color.Black.copy(alpha = 0.48f))
                    .padding(horizontal = 12.dp, vertical = 5.dp),
                color = Color.White,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
