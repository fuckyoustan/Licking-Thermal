package lickt

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
@Suppress("UNUSED_PARAMETER")
fun AppSettingsScreen(state: AppState, entry: AppEntry, backdrop: Backdrop) {
    val conf = entry.conf
    val zoneLabels = listOf(state.t("zoneKill"), state.t("zoneSpoof"))
    val zoneIndex = if (conf.zone == "0") 1 else 0

    Column(Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier.size(48.dp)
                    .clip(RoundedCornerShape(24.dp))
                    .semantics {
                        contentDescription = state.t("navApps")
                        role = Role.Button
                    }
                    .clickable { state.editingPkg = null },
                contentAlignment = Alignment.Center,
            ) {
                Text("←", fontSize = 24.sp, color = MiuixTheme.colorScheme.onSurface)
            }
            Text(
                text = state.t("asSectionApp"),
                modifier = Modifier.weight(1f).padding(start = 8.dp),
                color = MiuixTheme.colorScheme.onSurface,
                fontSize = 18.sp,
                fontWeight = FontWeight.Medium,
            )
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(bottom = 28.dp),
        ) {
            item {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 20.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    AppArtwork(entry.packageName, entry.label, 68.dp)
                    Text(
                        text = entry.label,
                        color = MiuixTheme.colorScheme.onSurface,
                        fontSize = 24.sp,
                        fontWeight = FontWeight.Medium,
                        textAlign = TextAlign.Center,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = entry.packageName,
                        color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                        fontSize = 14.sp,
                        textAlign = TextAlign.Center,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            item { SmallTitle(state.t("asSectionApp")) }
            item {
                PrefCard {
                    SwitchPreference(
                        checked = entry.active,
                        onCheckedChange = { on ->
                            if (!state.hostReady) return@SwitchPreference
                            val updated = entry.copy(active = on)
                            saveEntry(state, updated) {
                                toast(state.t(if (on) "toastAppEnabled" else "toastAppDisabled"))
                            }
                        },
                        title = state.t("asEnableTweaks"),
                        enabled = state.hostReady,
                    )
                }
            }
            item { SmallTitle(state.t("asSectionPref")) }
            item {
                PrefCard {
                    SwitchPreference(
                        checked = conf.isCustomized,
                        onCheckedChange = { on ->
                            if (!state.hostReady) return@SwitchPreference
                            saveEntry(state, entry.withConfig { isCustomized = on }) {
                                toast(state.t(if (on) "toastCustomUnlocked" else "toastGlobalSettings"))
                            }
                        },
                        title = state.t("asCustomConfig"),
                        summary = state.t("asCustomConfigDesc"),
                        enabled = state.hostReady,
                    )
                    val enabled = conf.isCustomized
                    SwitchPreference(
                        checked = conf.agg,
                        onCheckedChange = { on ->
                            if (!state.hostReady) return@SwitchPreference
                            saveEntry(state, entry.withConfig { agg = on; isCustomized = true }) {
                                toast("${state.t("aggMode")} ${state.t(if (on) "actionOn" else "actionOff")}")
                            }
                        },
                        title = state.t("aggMode"),
                        summary = state.t("asAggModeDesc"),
                        enabled = enabled && state.hostReady,
                    )
                    if (conf.agg) {
                        SwitchPreference(
                            checked = conf.aggHal,
                            onCheckedChange = { on ->
                                if (!state.hostReady) return@SwitchPreference
                                saveEntry(state, entry.withConfig { aggHal = on; isCustomized = true }) {
                                    toast(state.t("toastSaved"))
                                }
                            },
                            title = state.t("disableHal"),
                            summary = state.t("asDisableHalDesc"),
                            enabled = enabled && state.hostReady,
                        )
                    }
                    OverlayDropdownPreference(
                        title = state.t("thermZone"),
                        summary = state.t("asZoneDesc"),
                        items = zoneLabels,
                        selectedIndex = zoneIndex,
                        onSelectedIndexChange = { idx ->
                            if (!state.hostReady) return@OverlayDropdownPreference
                            val value = if (idx == 1) "0" else "1"
                            saveEntry(state, entry.withConfig { zone = value; isCustomized = true }) {
                                toast("${state.t("thermZone")}: ${zoneLabels.getOrElse(idx) { zoneLabels[0] }}")
                            }
                        },
                        enabled = enabled && state.hostReady,
                    )
                    if (conf.zone != "1") {
                        val policyIndex = state.policies.indexOf(conf.policy).coerceAtLeast(0)
                        OverlayDropdownPreference(
                            title = state.t("thermPolicy"),
                            summary = state.t("asPolicyDesc"),
                            items = state.policies,
                            selectedIndex = policyIndex,
                            onSelectedIndexChange = { idx ->
                                if (!state.hostReady) return@OverlayDropdownPreference
                                val value = state.policies.getOrNull(idx) ?: return@OverlayDropdownPreference
                                saveEntry(state, entry.withConfig { policy = value; isCustomized = true }) {
                                    toast("${state.t("toastPolicyUpdated")} $value")
                                }
                            },
                            enabled = enabled && state.hostReady,
                        )
                    }
                }
            }
        }
    }
}

private fun AppEntry.withConfig(update: AppConfig.() -> Unit): AppEntry {
    val nextConfig = conf.copy().apply(update)
    return copy(conf = nextConfig)
}

private fun saveEntry(state: AppState, updated: AppEntry, onSuccess: () -> Unit) {
    val snapshot = state.apps.map { if (it.packageName == updated.packageName) updated else it }
    state.saveApps(snapshot) {
        state.apps = snapshot
        onSuccess()
    }
}
