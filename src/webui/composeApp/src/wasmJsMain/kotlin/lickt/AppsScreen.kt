package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.text.font.FontWeight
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


// ---------- Apps screen ----------

@Composable
fun AppsScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop? = null) {
    var query by remember { mutableStateOf("") }

    Column(Modifier.fillMaxSize()) {
        PrefCard(backdrop, state.blur) {
            TextField(
                value = query,
                onValueChange = { query = it },
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp),
                label = state.t("searchPlaceholder"),
                useLabelAsPlaceholder = true,
                singleLine = true,
                leadingIcon = {
                    Icon(
                        imageVector = MiuixIcons.Symbol.Search.toImageVector(),
                        contentDescription = state.t("searchPlaceholder"),
                        tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    )
                },
            )
        }

        if (!state.hostReady) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) { HostUnavailable(state, backdrop = backdrop, glassEnabled = state.blur) }
        } else if (state.appsLoading && state.apps.isEmpty()) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Text(state.t("loadingApps"), color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
            }
        } else if (state.appsError && state.apps.isEmpty()) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                TextButton(state.t("appsLoadFailed"), onClick = { state.loadApps() })
            }
        } else {
            val q = query.lowercase()
            val filtered = state.apps.filter {
                q.isEmpty() || it.label.lowercase().contains(q) || it.packageName.lowercase().contains(q)
            }
            if (filtered.isEmpty()) {
                Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                    Text(state.t("noApps"), color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
                }
            } else {
                LazyColumn(
                    modifier = Modifier.weight(1f).fillMaxWidth().nestedScroll(scrollBehavior.nestedScrollConnection),
                    contentPadding = PaddingValues(top = 4.dp, bottom = 24.dp),
                ) {
                    items(filtered, key = { it.packageName }) { entry ->
                        AppRow(state, entry, backdrop)
                    }
                }
            }
        }
    }
}

@Composable
private fun AppRow(state: AppState, entry: AppEntry, backdrop: Backdrop?) {
    val iconB64 = remember(entry.packageName) { mutableStateOf<String?>(null) }
    LaunchedEffect(entry.packageName) {
        val b64 = loadIcon(entry.packageName)
        iconB64.value = b64.ifEmpty { null }
    }
    val bitmap = remember(iconB64.value) {
        iconB64.value?.let { b64 -> decodeBase64(b64)?.let { decodeImage(it) } }
    }

    PrefCard(backdrop, state.blur) {
        BasicComponent(
            modifier = Modifier.fillMaxWidth(),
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
                contentDescription = label,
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
