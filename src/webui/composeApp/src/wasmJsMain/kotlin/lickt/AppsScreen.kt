package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextButton
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.Search
import top.yukonga.miuix.kmp.symbol.toImageVector
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun AppsScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop? = null) {
    val queryState = rememberTextFieldState()
    val query = queryState.text.toString()
    val q = query.trim().lowercase()
    val filtered = state.apps.filter {
        q.isEmpty() || it.label.lowercase().contains(q) || it.packageName.lowercase().contains(q)
    }

    Column(Modifier.fillMaxSize()) {
        Text(
            text = state.t("navApps"),
            modifier = Modifier.fillMaxWidth().padding(start = 16.dp, top = 8.dp, bottom = 10.dp),
            color = MiuixTheme.colorScheme.onSurface,
            fontSize = 32.sp,
            fontWeight = FontWeight.Normal,
        )
        Box(
            Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp)
                .heightIn(min = 45.dp)
                .clip(RoundedCornerShape(24.dp))
                .background(MiuixTheme.colorScheme.surfaceContainerHigh),
        ) {
            TextField(
                state = queryState,
                modifier = Modifier.fillMaxWidth().padding(end = if (query.isNotEmpty()) 44.dp else 0.dp),
                label = state.t("searchPlaceholder"),
                useLabelAsPlaceholder = true,
                lineLimits = TextFieldLineLimits.SingleLine,
                leadingIcon = {
                    Icon(
                        imageVector = MiuixIcons.Symbol.Search.toImageVector(),
                        contentDescription = state.t("searchPlaceholder"),
                        tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                },
            )
            if (query.isNotEmpty()) {
                TextButton(
                    text = "×",
                    onClick = { queryState.edit { replace(0, length, "") } },
                    modifier = Modifier.align(Alignment.CenterEnd)
                        .semantics { contentDescription = state.t("clearSearch") },
                )
            }
        }

        when {
            !state.hostReady -> CenterMessage(state.t("hostUnavailable"), Modifier.weight(1f))
            state.appsLoading && state.apps.isEmpty() -> CenterMessage(state.t("loadingApps"), Modifier.weight(1f))
            state.appsError && state.apps.isEmpty() -> Box(
                Modifier.weight(1f).fillMaxWidth(),
                contentAlignment = Alignment.Center,
            ) {
                TextButton(state.t("appsLoadFailed"), onClick = { state.loadApps() })
            }
            filtered.isEmpty() -> CenterMessage(state.t("noApps"), Modifier.weight(1f))
            else -> LazyColumn(
                modifier = Modifier.weight(1f).fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 4.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .background(MiuixTheme.colorScheme.surfaceContainer)
                    .nestedScroll(scrollBehavior.nestedScrollConnection),
                contentPadding = PaddingValues(bottom = 96.dp),
            ) {
                itemsIndexed(filtered, key = { _, entry -> entry.packageName }) { index, entry ->
                    Column {
                        AppRow(state, entry)
                        if (index < filtered.lastIndex) {
                            Box(
                                Modifier.fillMaxWidth().padding(start = 68.dp)
                                    .height(1.dp)
                                    .background(MiuixTheme.colorScheme.onSurface.copy(alpha = 0.08f)),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun CenterMessage(message: String, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        Text(message, color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
    }
}

@Composable
private fun AppRow(state: AppState, entry: AppEntry) {
    val iconModifier = Modifier.size(40.dp)
    BasicComponent(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp),
        title = entry.label,
        summary = entry.packageName,
    startAction = { AppArtwork(entry.packageName, entry.label, 40.dp) },
        endActions = {
            if (entry.active) {
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .background(MiuixTheme.colorScheme.primary.copy(alpha = 0.16f))
                        .padding(horizontal = 10.dp, vertical = 3.dp),
                ) {
                    Text(
                        text = state.t("enabledBadge"),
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
fun AppArtwork(packageName: String, label: String, size: Dp) {
    var iconB64 by remember(packageName) { mutableStateOf<String?>(null) }
    LaunchedEffect(packageName) {
        iconB64 = loadIcon(packageName).ifEmpty { null }
    }
    val bitmap = remember(iconB64) {
        iconB64?.let { encoded -> decodeBase64(encoded)?.let(::decodeImage) }
    }
    AppArtworkImage(label, bitmap, Modifier.size(size))
}

@Composable
private fun AppArtworkImage(label: String, bitmap: ImageBitmap?, modifier: Modifier) {
    Box(
        modifier = modifier.clip(RoundedCornerShape(10.dp))
            .background(MiuixTheme.colorScheme.surfaceContainerHigh),
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = label,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Text(
                text = label.take(1).uppercase(),
                color = MiuixTheme.colorScheme.primary,
                fontWeight = FontWeight.Bold,
                fontSize = 20.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
