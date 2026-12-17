package lickt

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlin.io.encoding.ExperimentalEncodingApi

private val json = Json { ignoreUnknownKeys = true }

// ---------- Paths ----------
const val MODULE_DIR = "/data/adb/modules/LickingT"
const val CONF = "$MODULE_DIR/thermal.conf"
const val APP_CONFIGS_PATH = "$MODULE_DIR/AppConfigs.txt"
const val PORN_ARCHIVE_PATH = "$MODULE_DIR/PornArchive/PornCategories.txt"
const val STATUS_FILE_PATH = "$MODULE_DIR/CurrentState"
const val LOG_FILE_PATH = "$MODULE_DIR/LickT.log"

const val DEFAULT_SUPPORT_URL = "https://t.me/EverythingAboutArchive/221"
const val DEV_GITHUB_URL = "https://github.com/fuckyoustan"
const val DEV_TELEGRAM_URL = "https://t.me/EverythingAboutArchive"

// ---------- Shell helpers ----------

fun shellQuote(s: String): String = "'" + s.replace("'", "'\\''") + "'"

/** Read a whole file via cat; empty string on failure. */
suspend fun readFile(path: String): String {
    val r = exec("cat $path 2>/dev/null || true")
    return r.stdout
}

/** Old setConfigValue(): touch + sed/append. */
suspend fun setConfigValue(key: String, value: String): Boolean {
    val script =
        "if [ ! -f $CONF ]; then touch $CONF; fi; " +
            "if grep -q '^$key=' $CONF 2>/dev/null; then " +
            "sed -i \"s/^$key=.*/$key=$value/\" $CONF; " +
            "else echo '$key=$value' >> $CONF; fi"
    return exec(script).ok
}

/** Parse thermal.conf into a map of key -> value. */
suspend fun readConfig(): Map<String, String> {
    val content = readFile(CONF)
    val map = mutableMapOf<String, String>()
    content.lineSequence().forEach { line ->
        val t = line.trim()
        val idx = t.indexOf('=')
        if (idx > 0) map[t.substring(0, idx)] = t.substring(idx + 1)
    }
    return map
}

/** Open URL through am start. */
suspend fun openExternalLink(uri: String) {
    exec("am start -a android.intent.action.VIEW -d ${shellQuote(uri)} >/dev/null 2>&1 || true")
}

// ---------- Home data ----------

data class DeviceInfo(
    val version: String,
    val model: String,
    val android: String,
    val chipset: String,
    val kernel: String,
)

data class HomeData(
    val status: String,
    val pid: String,
    val device: DeviceInfo,
)

suspend fun loadHomeData(): HomeData {
    val state = readFile(STATUS_FILE_PATH).trim()
    val status = when (state) {
        "Horny" -> "active"
        "NotHorny" -> "balanced"
        else -> "disabled"
    }
    val pidOut = exec("pgrep -f $MODULE_DIR/service.sh 2>/dev/null || true").stdout.trim()
    val pid = pidOut.ifEmpty { "NULL" }
    val version = exec("grep '^version=' $MODULE_DIR/module.prop 2>/dev/null | head -n1 || true")
        .stdout.trim().removePrefix("version=").trim().ifEmpty { "Unknown" }
    val model = exec("getprop ro.product.model 2>/dev/null || true").stdout.trim().ifEmpty { "Unknown" }
    val android = exec("getprop ro.build.version.release 2>/dev/null || true").stdout.trim().ifEmpty { "Unknown" }
    val chipset = exec("getprop ro.board.platform 2>/dev/null || true").stdout.trim().ifEmpty { "Unknown" }
    val kernel = exec("uname -r 2>/dev/null || true").stdout.trim().ifEmpty { "Unknown" }
    return HomeData(
        status = status,
        pid = pid,
        device = DeviceInfo(version, model, android, chipset, kernel),
    )
}

suspend fun saveLog(toastSaveFailed: (String) -> Unit): Boolean {
    val check = exec("[ -f $LOG_FILE_PATH ] && echo 1 || echo 0")
    if (check.stdout.trim() != "1") {
        return false
    }
    val res = exec(
        "mkdir -p /sdcard/Download && cp ${shellQuote(LOG_FILE_PATH)} '/sdcard/Download/LickT.log'",
    )
    if (!res.ok) toastSaveFailed(res.stderr.ifEmpty { res.stdout })
    return res.ok
}

// ---------- Apps data ----------

data class AppConfig(
    var agg: Boolean = false,
    var policy: String = "stepwise",
    var zone: String = "1",
    var aggHal: Boolean = false,
    var isCustomized: Boolean = false,
)

data class AppEntry(
    val packageName: String,
    val label: String,
    val active: Boolean,
    val conf: AppConfig,
)

private fun parsePkgInfo(jsonText: String): Map<String, String> {
    // result is a JSON array of objects with packageName + appLabel/label/appName
    val out = mutableMapOf<String, String>()
    try {
        val arr = json.parseToJsonElement(jsonText).jsonArray
        for (el in arr) {
            val obj = el.jsonObject
            val pkg = obj["packageName"]?.jsonPrimitive?.content ?: continue
            val label = (obj["appLabel"] ?: obj["label"] ?: obj["appName"])?.jsonPrimitive?.content
            if (label != null && label.isNotBlank()) out[pkg] = label
        }
    } catch (_: Exception) {
    }
    return out
}

suspend fun loadAppsCompat(): List<AppEntry> {
    val pornContent = readFile(PORN_ARCHIVE_PATH)
    val activeSet = pornContent.split('\n').map { it.trim() }.filter { it.isNotEmpty() }.toMutableSet()

    val appConfigs = mutableMapOf<String, AppConfig>()
    val configContent = readFile(APP_CONFIGS_PATH)
    configContent.split('\n').forEach { line ->
        val parts = line.trim().split(':')
        if (parts.isEmpty() || parts[0].isEmpty()) return@forEach
        val conf = when (parts.size) {
            3 -> AppConfig(agg = parts[1] == "1", policy = parts[2], zone = "1", aggHal = false, isCustomized = true)
            else -> AppConfig(
                agg = parts[1] == "1",
                policy = parts[2],
                zone = parts.getOrElse(3) { "1" },
                aggHal = parts.getOrElse(4) { "0" } == "1",
                isCustomized = true,
            )
        }
        appConfigs[parts[0]] = conf
    }

    // Third-party packages
    val thirdOut = exec("pm list packages -3 2>/dev/null || true").stdout
    val thirdParty = mutableSetOf<String>()
    thirdOut.split('\n').forEach { line ->
        val pkg = line.trim().removePrefix("package:").trim()
        if (pkg.isNotEmpty()) thirdParty.add(pkg)
    }

    // All packages with uid
    val allOut = exec("pm list packages -U 2>/dev/null || true").stdout
    val rawPackages = mutableListOf<Pair<String, String>>() // pkg to uid
    val uidRegex = Regex("^package:(.+)\\s+uid:(\\d+)$")
    allOut.split('\n').forEach { line ->
        val m = uidRegex.matchEntire(line.trim())
        if (m != null) rawPackages.add(m.groupValues[1] to m.groupValues[2])
    }

    // Labels: batch query getPackagesInfo
    val labels = mutableMapOf<String, String>()
    val pending = rawPackages.map { it.first }
    var i = 0
    while (i < pending.size) {
        val batch = pending.subList(i, minOf(i + 60, pending.size))
        val jsonArr = "[" + batch.joinToString(",") { "\"" + it.replace("\"", "\\\"") + "\"" } + "]"
        val res = pmInfo(jsonArr)
        if (res.isNotBlank()) labels.putAll(parsePkgInfo(res))
        i += 60
    }

    val entries = rawPackages
        .filter { thirdParty.contains(it.first) }
        .map { (pkg, _) ->
            val active = activeSet.contains(pkg)
            val conf = appConfigs.getOrPut(pkg) { AppConfig() }
            AppEntry(pkg, labels[pkg] ?: pkg, active, conf)
        }
        .sortedWith(compareByDescending<AppEntry> { it.active }.thenBy { it.label.lowercase() })
    return entries
}

suspend fun saveAppConfigs(apps: List<AppEntry>): Boolean {
    val activePackages = apps.filter { it.active }.map { it.packageName }
    val customLines = apps
        .filter { it.active && it.conf.isCustomized }
        .map { "${it.packageName}:${if (it.conf.agg) "1" else "0"}:${it.conf.policy}:${it.conf.zone.ifEmpty { "1" }}:${if (it.conf.aggHal) "1" else "0"}" }
    // Keep both old files until both replacements succeed. Keep recovery files if rollback fails.
    val script = """
        txn=${'$'}(mktemp -d $MODULE_DIR/.webui-config.XXXXXX) || exit 1
        changed=0; committed=0; had_config=0; had_active=0
        cleanup() {
            result=${'$'}?
            trap - EXIT
            if [ "${'$'}changed" = 1 ] && [ "${'$'}committed" != 1 ]; then
                restored=1
                if [ "${'$'}had_config" = 1 ]; then
                    mv -f "${'$'}txn/config.old" $APP_CONFIGS_PATH || restored=0
                else rm -f $APP_CONFIGS_PATH || restored=0; fi
                if [ "${'$'}had_active" = 1 ]; then
                    mv -f "${'$'}txn/active.old" $PORN_ARCHIVE_PATH || restored=0
                else rm -f $PORN_ARCHIVE_PATH || restored=0; fi
                if [ "${'$'}restored" != 1 ]; then
                    echo "Recovery files retained at ${'$'}txn" >&2
                    exit 1
                fi
            fi
            rm -rf "${'$'}txn"
            exit "${'$'}result"
        }
        trap cleanup EXIT
        trap 'exit 1' HUP INT TERM
        if [ -e $APP_CONFIGS_PATH ]; then
            cp -p $APP_CONFIGS_PATH "${'$'}txn/config.old" || exit 1
            had_config=1
        fi
        if [ -e $PORN_ARCHIVE_PATH ]; then
            cp -p $PORN_ARCHIVE_PATH "${'$'}txn/active.old" || exit 1
            had_active=1
        fi
        printf %s ${shellQuote(customLines.joinToString("\n"))} > "${'$'}txn/config.new" || exit 1
        printf %s ${shellQuote(activePackages.joinToString("\n"))} > "${'$'}txn/active.new" || exit 1
        changed=1
        mv -f "${'$'}txn/config.new" $APP_CONFIGS_PATH || exit 1
        mv -f "${'$'}txn/active.new" $PORN_ARCHIVE_PATH || exit 1
        committed=1
    """.trimIndent()
    return exec(script).ok
}

/** Icon base64 for a package; '' if unavailable. */
suspend fun loadIcon(pkg: String): String = pmIcon(pkg)

// ---------- Thermal policies ----------

suspend fun fetchThermalPolicies(): List<String> {
    val out = exec("cat /sys/class/thermal/thermal_zone0/available_policies 2>/dev/null || true").stdout
    val list = out.split(Regex("\\s+")).map { it.trim() }.filter { it.isNotEmpty() }
    return list.ifEmpty { listOf("stepwise", "userspace", "power_allocator") }
}

suspend fun fetchCurrentPolicy(): String {
    return exec("cat /sys/class/thermal/thermal_zone0/policy 2>/dev/null || true").stdout.trim()
}

suspend fun applyPolicy(value: String): Boolean {
    return exec(
        "failed=0; for z in /sys/class/thermal/thermal_zone*; do " +
            "[ -e \"\$z/policy\" ] || continue; chmod 644 \"\$z/policy\" 2>/dev/null || failed=1; " +
            "echo ${shellQuote(value)} > \"\$z/policy\" 2>/dev/null || failed=1; done; " +
            "echo ${shellQuote(value)} > $MODULE_DIR/zpolicy 2>/dev/null || failed=1; exit \$failed",
    ).ok
}

// ---------- Panic ----------

suspend fun applyPanicState(disable: Boolean, onSuccess: () -> Unit, onFail: () -> Unit) {
    val panicScript = buildString {
        append("( write_val() { [ -f \"$1\" ] && { chmod +w \"$1\" 2>/dev/null; echo \"$2\" > \"$1\" 2>/dev/null; } }; ")
        append("IONICE=\"\"; command -v ionice >/dev/null 2>&1 && IONICE=\"ionice -c3\"; ")
        append("nice -n 19 \$IONICE find /proc/sys/ /sys/ \\( -name '*panic*' -o -name 'exception-trace' -o -name 'sched_schedstats' -o -name 'tracing_on' -o -name 'log_ecn_error' -o -name 'snapshot_crashdumper' -o -name 'use_spi_crc' \\) 2>/dev/null | while read -r p; do write_val \$p \"")
        append(if (disable) "0" else "1")
        append("\"; done; write_val \"/proc/sys/kernel/printk\" \"")
        append(if (disable) "0 0 0 0" else "1 1 1 1")
        append("\"; write_val \"/proc/sys/kernel/printk_devkmsg\" \"")
        append(if (disable) "off" else "on")
        append("\"; ) >/dev/null 2>&1 &")
    }
    val r = exec(panicScript)
    if (r.ok && setConfigValue("DISABLE_PANIC", if (disable) "1" else "0")) {
        onSuccess()
    } else {
        onFail()
    }
}

// ---------- Fast charge support ----------

suspend fun checkFastChargeSupport(): Boolean {
    val cached = storeGet("licking_fastcharge_support")
    if (cached == "true") return true
    if (cached == "false") return false
    val out = exec(
        "ls /sys/class/power_supply/*/constant_charge_current_max " +
            "/sys/class/power_supply/*/input_current_limit " +
            "/sys/class/power_supply/*/input_voltage_limit " +
            "/sys/class/power_supply/*/siop_level " +
            "/sys/class/power_supply/*/temp_warm " +
            "/sys/class/power_supply/*/charge_control_limit 2>/dev/null || true",
    ).stdout.trim()
    val supported = out.isNotEmpty()
    storeSet("licking_fastcharge_support", if (supported) "true" else "false")
    return supported
}

// ---------- Banner ----------

data class PickedImage(
    val name: String,
    val type: String,
    val size: Long,
    val dataUrl: String,
)

fun parsePickedImage(jsonText: String): PickedImage? {
    return try {
        val obj = json.parseToJsonElement(jsonText).jsonObject
        PickedImage(
            name = obj["name"]?.jsonPrimitive?.content ?: "",
            type = obj["type"]?.jsonPrimitive?.content ?: "",
            size = obj["size"]?.jsonPrimitive?.content?.toLongOrNull() ?: 0L,
            dataUrl = obj["dataUrl"]?.jsonPrimitive?.content ?: "",
        )
    } catch (_: Exception) {
        null
    }
}

private fun extFor(name: String, type: String): String {
    val m = Regex("\\.([A-Za-z0-9]+)$").find(name)
    if (m != null) {
        val e = m.groupValues[1].lowercase()
        val map = mapOf("jpeg" to "jpg", "jpg" to "jpg", "png" to "png", "gif" to "gif", "webp" to "webp", "bmp" to "bmp", "avif" to "avif", "ico" to "ico")
        if (map.containsKey(e)) return map[e]!!
    }
    val t = type.lowercase()
    return when {
        t.contains("png") -> "png"
        t.contains("gif") -> "gif"
        t.contains("webp") -> "webp"
        t.contains("bmp") -> "bmp"
        else -> "jpg"
    }
}

/** Detect the served webroot dir on device. */
suspend fun detectBannerDir(): String {
    val hint = bannerDirHint()
    val order = if (hint == "webui") {
        listOf("$MODULE_DIR/webui", "$MODULE_DIR/webroot")
    } else {
        listOf("$MODULE_DIR/webroot", "$MODULE_DIR/webui")
    }
    val script = buildString {
        append("for d in ")
        append(order.joinToString(" ") { shellQuote(it) })
        append("; do if [ -f \$d/index.html ]; then echo \$d; break; fi; done")
    }
    val out = exec(script).stdout.trim()
    return out.ifEmpty { "$MODULE_DIR/webroot" }
}

/** Returns banner bytes + cache-bust flag; null if none found (caller falls back to default asset). */
suspend fun loadBannerBytes(): ByteArray? {
    val dir = detectBannerDir()
    // existing custom file
    var custom = exec("ls ${shellQuote(dir)}/banner_custom.* 2>/dev/null | head -n1 || true").stdout.trim()
    if (custom.isEmpty()) {
        // restore from /data/adb/licking_banner.*
        exec("b=\$(ls /data/adb/licking_banner.* 2>/dev/null | head -n1); if [ -n \"\$b\" ]; then cp \"\$b\" \"${shellQuote(dir)}/banner_custom.\${b##*.}\"; fi || true")
        custom = exec("ls ${shellQuote(dir)}/banner_custom.* 2>/dev/null | head -n1 || true").stdout.trim()
    }
    if (custom.isNotEmpty()) {
        val base = custom.substringAfterLast('/')
        val bytes = fetchBytes(base)
        if (bytes != null) return bytes
    }    // localStorage dataURL fallback
    val dataUrl = storeGet("licking_banner_data")
    if (dataUrl.startsWith("data:")) {
        val b64 = dataUrl.substringAfter("base64,", "")
        if (b64.isNotEmpty()) {
            decodeBase64(b64)?.let { return it }
        }
    }
    return null
}

@OptIn(ExperimentalEncodingApi::class)
suspend fun writeBannerFile(dataUrl: String, ext: String): Boolean {
    val commaIdx = dataUrl.indexOf(',')
    if (commaIdx < 0) return false
    val b64 = dataUrl.substring(commaIdx + 1)
    val dir = detectBannerDir()
    val target = "$dir/banner_custom.$ext"
    val staged = "$dir/.banner_custom.pending"
    val expected = decodeBase64(b64)?.size ?: return false
    if (expected == 0) return false

    val tmpB64 = "/data/adb/.lick_banner.b64"
    exec("rm -f $tmpB64 || true")
    var chunk = 0
    var i = 0
    while (i < b64.length) {
        val part = b64.substring(i, minOf(i + 90000, b64.length))
        val r = if (chunk == 0) {
            exec("printf %s ${shellQuote(part)} > $tmpB64")
        } else {
            exec("printf %s ${shellQuote(part)} >> $tmpB64")
        }
        if (!r.ok) return false
        chunk++
        i += 90000
    }
    val result = exec(
        "trap 'rm -f $tmpB64 ${shellQuote(staged)}' EXIT; " +
            "base64 -d $tmpB64 > ${shellQuote(staged)} 2>/dev/null && " +
            "[ \"\$(wc -c < ${shellQuote(staged)})\" -eq $expected ] && " +
            "mv -f ${shellQuote(staged)} ${shellQuote(target)}",
    )
    if (!result.ok) return false
    // The served file is committed. The upgrade backup must not turn success into failure.
    exec(
        "for f in ${shellQuote(dir)}/banner_custom.*; do " +
            "[ \"\$f\" = ${shellQuote(target)} ] || rm -f \"\$f\"; done; " +
            "cp ${shellQuote(target)} /data/adb/.licking_banner.pending && " +
            "mv -f /data/adb/.licking_banner.pending /data/adb/licking_banner.$ext && " +
            "{ for f in /data/adb/licking_banner.*; do " +
            "[ \"\$f\" = /data/adb/licking_banner.$ext ] || rm -f \"\$f\"; done; }; true",
    )
    storeSet("licking_banner_data", dataUrl)
    storeSet("licking_banner_custom", "1")
    return true
}

suspend fun pickAndSaveBanner(scope: CoroutineScope, onResult: (Boolean, String) -> Unit) {
    scope.launch(Dispatchers.Default) {
        val raw = pickImage()
        if (raw.isEmpty()) {
            onResult(false, "cancel")
            return@launch
        }
        val img = parsePickedImage(raw)
        if (img == null || img.dataUrl.isEmpty()) {
            onResult(false, "read")
            return@launch
        }
        if (img.size > 5 * 1024 * 1024) {
            onResult(false, "size")
            return@launch
        }
        val okType = img.type.startsWith("image/") ||
            Regex("\\.(png|jpe?g|gif|webp|bmp|avif|ico)$", RegexOption.IGNORE_CASE).containsMatchIn(img.name)
        if (!okType) {
            onResult(false, "type")
            return@launch
        }
        val ok = writeBannerFile(img.dataUrl, extFor(img.name, img.type))
        onResult(ok, if (ok) "saved" else "failed")
    }
}

suspend fun resetBanner(): Boolean {
    val dir = detectBannerDir()
    val result = exec(
        "rm -f ${shellQuote(dir)}/banner_custom.* $MODULE_DIR/webroot/banner_custom.* " +
            "$MODULE_DIR/webui/banner_custom.* /data/adb/licking_banner.* 2>/dev/null",
    )
    if (!result.ok) return false
    storeRemove("licking_banner_custom")
    storeRemove("licking_banner_data")
    return true
}

// ---------- Monet ----------

private fun parseCssColor(v: String): String? {
    val t = v.trim()
    Regex("#([0-9A-Fa-f]{6})").find(t)?.let { return "#${it.groupValues[1]}" }
    Regex("#([0-9A-Fa-f]{3})(?![0-9A-Fa-f])").find(t)?.let {
        val s = it.groupValues[1]
        return "#" + s.map { c -> "$c$c" }.joinToString("")
    }
    Regex("rgba?\\(\\s*(\\d+)\\s*,\\s*(\\d+)\\s*,\\s*(\\d+)").find(t)?.let { m ->
        val r = m.groupValues[1].toInt().coerceIn(0, 255)
        val g = m.groupValues[2].toInt().coerceIn(0, 255)
        val b = m.groupValues[3].toInt().coerceIn(0, 255)
        return "#" + r.toString(16).padStart(2, '0').uppercase() + g.toString(16).padStart(2, '0').uppercase() + b.toString(16).padStart(2, '0').uppercase()
    }
    return null
}

/** Fetch /internal/colors.css and extract --primary; null if unavailable. */
suspend fun fetchMonetSeed(): String? {
    val css = fetchText("/internal/colors.css") ?: return null
    for (line in css.lineSequence()) {
        val idx = line.indexOf("--primary")
        if (idx >= 0) {
            val colon = line.indexOf(':', idx)
            val semi = line.indexOf(';', colon)
            val value = line.substring(colon + 1, if (semi > colon) semi else line.length)
            parseCssColor(value)?.let { return it }
        }
    }
    return null
}

fun hexToColor(hex: String): androidx.compose.ui.graphics.Color {
    val t = hex.removePrefix("#")
    val v = t.toLongOrNull(16) ?: return androidx.compose.ui.graphics.Color(0xFF277AF7)
    return androidx.compose.ui.graphics.Color(0xFF000000 or v)
}

// ---------- Misc ----------

suspend fun openSupport() = openExternalLink(DEFAULT_SUPPORT_URL)

suspend fun applyFullScreen(on: Boolean): Boolean {
    val ok = fullScreen(on)
    return ok || !on // disabling never fails meaningfully
}
