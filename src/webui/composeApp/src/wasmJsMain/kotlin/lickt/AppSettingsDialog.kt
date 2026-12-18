package lickt

import androidx.compose.runtime.Composable
import androidx.compose.foundation.layout.Column
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.blur.Backdrop
import top.yukonga.miuix.kmp.glass.glassDialogSurface
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.overlay.OverlayDialog
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference

@Composable
fun AppSettingsDialog(state: AppState, entry: AppEntry, backdrop: Backdrop) {
    val conf = entry.conf
    val zoneLabels = listOf(state.t("zoneKill"), state.t("zoneSpoof"))
    val zoneIndex = if (conf.zone == "0") 1 else 0

    OverlayDialog(
        show = true,
        title = entry.label,
        summary = entry.packageName,
        onDismissRequest = { state.editingPkg = null },
        surface = if (state.blur) glassDialogSurface(backdrop = backdrop) else null,
        content = {
            Column {
                SmallTitle(state.t("asSectionApp"))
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
                SmallTitle(state.t("asSectionPref"))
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
                            saveEntry(state, entry.withConfig { aggHal = on; isCustomized = true }) { toast(state.t("toastSaved")) }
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
        },
    )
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
