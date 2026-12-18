package lickt

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.blur.Backdrop
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.ScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextButton
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme

// ---------- Settings screen ----------

@Composable
fun SettingsScreen(state: AppState, scrollBehavior: ScrollBehavior, backdrop: Backdrop? = null) {
    val scope = rememberCoroutineScope()
    var developerAvatar by remember { mutableStateOf<ImageBitmap?>(null) }

    LaunchedEffect(Unit) {
        developerAvatar = fetchBytes("assets/shit.jpg")?.let(::decodeImage)
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize().nestedScroll(scrollBehavior.nestedScrollConnection),
        contentPadding = PaddingValues(bottom = 24.dp),
    ) {
        item {
            Text(
                text = state.t("navSettings"),
                modifier = Modifier.fillMaxWidth().padding(start = 16.dp, top = 8.dp, bottom = 10.dp),
                color = MiuixTheme.colorScheme.onSurface,
                fontSize = 32.sp,
                fontWeight = FontWeight.Normal,
            )
        }
        if (!state.hostReady) item { HostUnavailable(state, backdrop = backdrop, glassEnabled = state.blur) }
        // ---- Global Config ----
        item { SmallTitle(state.t("thermalConfig")) }
        item {
            PrefCard(backdrop, state.blur) {
                SwitchPreference(
                    checked = state.hal,
                    onCheckedChange = { on ->
                        state.setGlobal("HAL", if (on) "1" else "0") { state.hal = on }
                    },
                    title = state.t("aggMode"),
                    enabled = state.hostReady,
                    endActions = {
                        InfoIcon(onClick = { state.infoKey = "aggressive" }, description = state.t("aggMode"))
                    },
                )
                if (state.hal) {
                    SwitchPreference(
                        checked = state.aggHal,
                        onCheckedChange = { on ->
                        state.setGlobal("AggHal", if (on) "1" else "0") { state.aggHal = on }
                        },
                        title = state.t("disableHal"),
                        enabled = state.hostReady,
                        endActions = {
                            InfoIcon(onClick = { state.infoKey = "disableHal" }, description = state.t("disableHal"))
                        },
                    )
                }
                SwitchPreference(
                    checked = state.disablePanic,
                    onCheckedChange = { on ->
                        if (!state.hostReady) return@SwitchPreference
                        scope.launch(Dispatchers.Default) {
                            applyPanicState(
                                disable = on,
                                onSuccess = { state.disablePanic = on; toast(state.t("toastSaved")) },
                                onFail = { toast(state.t("toastFailed")) },
                            )
                        }
                    },
                    title = state.t("disablePanic"),
                    enabled = state.hostReady,
                    endActions = {
                        InfoIcon(onClick = { state.infoKey = "kernelPanic" }, description = state.t("disablePanic"))
                    },
                )
                if (state.mode == "automatic" && state.fastChargeSupported) {
                    SwitchPreference(
                        checked = state.charge,
                        onCheckedChange = { on ->
                        state.setGlobal("Charge", if (on) "1" else "0") { state.charge = on }
                        },
                        title = state.t("fastCharge"),
                        enabled = state.hostReady,
                        endActions = {
                            InfoIcon(onClick = { state.infoKey = "fastCharge" }, description = state.t("fastCharge"))
                        },
                    )
                }
                OverlayDropdownPreference(
                    title = state.t("opMode"),
                    items = listOf(
                        state.t("modeAuto"),
                        state.t("modeStatic"),
                    ),
                    selectedIndex = if (state.mode == "automatic") 0 else 1,
                    onSelectedIndexChange = { idx ->
                        val value = if (idx == 0) "automatic" else "static"
                        state.setGlobal("MODE", if (idx == 0) "auto" else "static") { state.mode = value }
                    },
                    enabled = state.hostReady,
                    startAction = {
                        InfoIcon(onClick = { state.infoKey = "modeOptions" }, description = state.t("opMode"))
                    },
                )
                OverlayDropdownPreference(
                    title = state.t("thermZone"),
                    items = listOf(
                        state.t("zoneKill"),
                        state.t("zoneSpoof"),
                    ),
                    selectedIndex = if (state.zone == "0") 1 else 0,
                    onSelectedIndexChange = { idx ->
                        val value = if (idx == 1) "0" else "1"
                        state.setGlobal("ZONE", value) { state.zone = value }
                    },
                    enabled = state.hostReady,
                    startAction = {
                        InfoIcon(onClick = { state.infoKey = "thermalZone" }, description = state.t("thermZone"))
                    },
                )
                if (state.zone != "1") {
                    OverlayDropdownPreference(
                        title = state.t("thermPolicy"),
                        items = state.policies,
                        selectedIndex = state.policies.indexOf(state.currentPolicy).coerceAtLeast(0),
                        onSelectedIndexChange = { idx ->
                            if (!state.hostReady) return@OverlayDropdownPreference
                            val value = state.policies.getOrNull(idx) ?: run {
                                state.infoKey = null
                                return@OverlayDropdownPreference
                            }
                            state.applyGlobalPolicy(value)
                        },
                        enabled = state.hostReady,
                        startAction = {
                            InfoIcon(onClick = { state.infoKey = "zonePolicy" }, description = state.t("thermPolicy"))
                        },
                    )
                }
            }
        }

        // ---- Appearance ----
        item { SmallTitle(state.t("setSectionAppearance")) }
        item {
            PrefCard(backdrop, state.blur) {
                BasicComponent(
                    title = state.t("setBannerChange"),
                    summary = state.t("setBannerFormats"),
                    enabled = state.hostReady,
                    onClick = {
                        if (!state.hostReady) return@BasicComponent
                        scope.launch(Dispatchers.Default) {
                            pickAndSaveBanner(state.scope) { ok, reason ->
                                when {
                                    ok -> {
                                        toast(state.t("bannerSaved"))
                                        state.refreshBanner()
                                    }
                                    reason == "size" -> toast(state.t("bannerTooBig"))
                                    reason == "type" -> toast(state.t("bannerBadType"))
                                    reason == "read" -> toast(state.t("bannerReadFailed"))
                                    reason == "failed" -> state.reportWriteFailure()
                                }
                            }
                        }
                    },
                )
                ArrowPreference(
                    title = state.t("setBannerReset"),
                    enabled = state.hostReady,
                    onClick = {
                        if (!state.hostReady) return@ArrowPreference
                        scope.launch(Dispatchers.Default) {
                            if (resetBanner()) {
                                toast(state.t("bannerReset"))
                                state.refreshBanner()
                            } else state.reportWriteFailure()
                        }
                    },
                )
                SwitchPreference(
                    checked = state.monet,
                    onCheckedChange = { state.setMonet(it) },
                    title = state.t("setMonet"),
                    summary = state.t("setMonetDesc"),
                )
                SwitchPreference(
                    checked = state.blur,
                    onCheckedChange = { on -> state.setBlur(on) },
                    title = state.t("setBlur"),
                    summary = state.t("setBlurDesc"),
                )
                if (state.blur) {
                    OverlayDropdownPreference(
                        title = state.t("setBlurMode"),
                        items = listOf(state.t("blurGaussian"), state.t("blurProgressive")),
                        selectedIndex = if (state.blurMode == "progressive") 1 else 0,
                        onSelectedIndexChange = { idx ->
                            state.setBlur(true, if (idx == 1) "progressive" else "gaussian")
                        },
                    )
                }
            }
        }

        // ---- General ----
        item { SmallTitle(state.t("setSectionGeneral")) }
        item {
            PrefCard(backdrop, state.blur) {
                OverlayDropdownPreference(
                    title = state.t("setLang"),
                    items = langNames().map { it.second },
                    selectedIndex = langNames().indexOfFirst { it.first == state.lang }.coerceAtLeast(0),
                    onSelectedIndexChange = { idx ->
                        langNames().getOrNull(idx)?.let { state.setLang(it.first) }
                    },
                )
                SwitchPreference(
                    checked = state.fullscreen,
                    onCheckedChange = { on -> state.applyFullscreen(on) },
                    title = state.t("setFullscreen"),
                    summary = state.t("setFullscreenDesc"),
                    enabled = state.hostReady,
                )
            }
        }

        // ---- Developer ----
        item { SmallTitle(state.t("setSectionDev")) }
        item {
            PrefCard(backdrop, state.blur) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 20.dp),
                    horizontalAlignment = androidx.compose.ui.Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    val avatar = developerAvatar
                    if (avatar != null) {
                        Image(
                            bitmap = avatar,
                            contentDescription = "Developer avatar",
                            contentScale = ContentScale.Crop,
                            modifier = Modifier.size(72.dp).clip(CircleShape),
                        )
                    } else {
                        Box(
                            Modifier.size(72.dp).clip(CircleShape)
                                .background(MiuixTheme.colorScheme.surfaceContainerHigh),
                            contentAlignment = androidx.compose.ui.Alignment.Center,
                        ) {
                            Text("F", color = MiuixTheme.colorScheme.onSurfaceVariantSummary, fontSize = 28.sp)
                        }
                    }
                    Text(
                        text = "@fuckyoustan",
                        color = MiuixTheme.colorScheme.onSurface,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Text(state.t("devDescFull"), color = MiuixTheme.colorScheme.onSurfaceVariantSummary)
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        TextButton(
                            text = state.t("devGithub"),
                            onClick = { scope.launch { openExternalLink(DEV_GITHUB_URL) } },
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(
                            text = state.t("devTelegram"),
                            onClick = { scope.launch { openExternalLink(DEV_TELEGRAM_URL) } },
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }
    }
}
