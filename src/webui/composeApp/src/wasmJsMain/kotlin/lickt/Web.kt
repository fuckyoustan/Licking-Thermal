package lickt

import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickExec(cmd, cb) {
        try {
            var k = window.ksu;
            if (!k || typeof k.exec !== 'function') { cb(-1, '', 'ksu bridge unavailable'); return; }
            var name = '__lickCb_' + Date.now() + '_' + Math.floor(Math.random() * 100000);
            window[name] = function (errno, stdout, stderr) {
                try { delete window[name]; } catch (e) { window[name] = undefined; }
                cb(errno | 0, String(stdout == null ? '' : stdout), String(stderr == null ? '' : stderr));
            };
            k.exec(cmd, JSON.stringify({}), name);
        } catch (e) {
            cb(-2, '', String(e));
        }
    }
    """,
)
private external fun lickExecJs(cmd: String, cb: (Int, String, String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickHostAvailable() {
        try { return !!(window.ksu && typeof window.ksu.exec === 'function'); }
        catch (e) { return false; }
    }
    """,
)
private external fun lickHostAvailableJs(): Boolean

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickFetchText(url, onOk, onErr) {
        try {
            fetch(url, { cache: 'no-store' })
                .then(function (r) { if (!r.ok) { onErr('http ' + r.status); return null; } return r.text(); })
                .then(function (t) { if (t !== null) onOk(t); })
                .catch(function (e) { onErr(String(e)); });
        } catch (e) { onErr(String(e)); }
    }
    """,
)
private external fun lickFetchTextJs(url: String, onOk: (String) -> Unit, onErr: (String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickFetchBytes(url, onOk, onErr) {
        try {
            fetch(url, { cache: 'no-store' })
                .then(function (r) { if (!r.ok) { onErr('http ' + r.status); return null; } return r.arrayBuffer(); })
                .then(function (buf) {
                    if (buf === null) return;
                    var bytes = new Uint8Array(buf);
                    var chunks = [];
                    var step = 0x8000;
                    for (var i = 0; i < bytes.length; i += step) {
                        chunks.push(String.fromCharCode.apply(null, bytes.subarray(i, i + step)));
                    }
                    onOk(btoa(chunks.join('')));
                })
                .catch(function (e) { onErr(String(e)); });
        } catch (e) { onErr(String(e)); }
    }
    """,
)
private external fun lickFetchBytesJs(url: String, onOk: (String) -> Unit, onErr: (String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickStoreGet(key) {
        try { var v = window.localStorage.getItem(key); return v == null ? '' : v; } catch (e) { return ''; }
    }
    """,
)
private external fun lickStoreGetJs(key: String): String

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickStoreSet(key, val) {
        try { window.localStorage.setItem(key, val); } catch (e) {}
    }
    """,
)
private external fun lickStoreSetJs(key: String, value: String)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickStoreRemove(key) {
        try { window.localStorage.removeItem(key); } catch (e) {}
    }
    """,
)
private external fun lickStoreRemoveJs(key: String)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickToast(msg) {
        try {
            if (window.ksu && typeof window.ksu.toast === 'function') { window.ksu.toast(msg); return; }
        } catch (e) {}
        try { if (window.__lickToast) { window.__lickToast(msg); return; } } catch (e) {}
        if (typeof console !== 'undefined') console.log('[lick-toast] ' + msg);
    }
    """,
)
private external fun lickToastJs(msg: String)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickFullScreen(on) {
        try {
            var k = window.ksu;
            if (k && typeof k.fullScreen === 'function') { k.fullScreen(!!on); return true; }
        } catch (e) {}
        return false;
    }
    """,
)
private external fun lickFullScreenJs(on: Boolean): Boolean

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickEdgeToEdge() {
        try {
            var k = window.ksu;
            if (k && typeof k.enableEdgeToEdge === 'function') { k.enableEdgeToEdge(true); }
        } catch (e) {}
    }
    """,
)
private external fun lickEdgeToEdgeJs()

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickPmInfo(pkgsJson, cb) {
        function normalize(v) {
            if (v == null) return '';
            if (typeof v === 'string') return v;
            try { return JSON.stringify(v); } catch (e) { return ''; }
        }
        try {
            var k = window.ksu;
            if (!k) { cb(''); return; }
            var target = (k.pm && typeof k.pm === 'function') ? k.pm() : k;
            var fn = target && target.getPackagesInfo ? target.getPackagesInfo : k.getPackagesInfo;
            if (typeof fn !== 'function') { cb(''); return; }
            var res = fn.call(target && target.getPackagesInfo ? target : k, pkgsJson);
            if (res && typeof res.then === 'function') {
                res.then(function (v) { cb(normalize(v)); }).catch(function () { cb(''); });
            } else {
                cb(normalize(res));
            }
        } catch (e) { cb(''); }
    }
    """,
)
private external fun lickPmInfoJs(pkgsJson: String, cb: (String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickPmIcons(pkg, cb) {
        function extract(v, p) {
            if (v == null) return '';
            if (typeof v === 'string') {
                try { v = JSON.parse(v); } catch (e) { return ''; }
            }
            if (v && typeof v === 'object') {
                if (v[p]) return String(v[p]);
                if (v.icons && v.icons[p]) return String(v.icons[p]);
            }
            return '';
        }
        try {
            var k = window.ksu;
            if (!k || typeof k.getPackagesIcons !== 'function') { cb(''); return; }
            var res = k.getPackagesIcons(JSON.stringify([pkg]));
            if (res && typeof res.then === 'function') {
                res.then(function (v) { cb(extract(v, pkg)); }).catch(function () { cb(''); });
            } else {
                cb(extract(res, pkg));
            }
        } catch (e) { cb(''); }
    }
    """,
)
private external fun lickPmIconsJs(pkg: String, cb: (String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickPickImage(cb) {
        try {
            var input = document.createElement('input');
            input.type = 'file';
            input.accept = 'image/*';
            input.style.position = 'fixed';
            input.style.left = '-9999px';
            input.style.top = '-9999px';
            document.body.appendChild(input);
            input.onchange = function () {
                var f = input.files && input.files[0];
                if (!f) { try { document.body.removeChild(input); } catch (e) {} cb(''); return; }
                var reader = new FileReader();
                reader.onload = function () {
                    try { document.body.removeChild(input); } catch (e) {}
                    cb(JSON.stringify({ name: f.name || '', type: f.type || '', size: f.size || 0, dataUrl: String(reader.result || '') }));
                };
                reader.onerror = function () {
                    try { document.body.removeChild(input); } catch (e) {}
                    cb(JSON.stringify({ name: f.name || '', type: f.type || '', size: f.size || 0, dataUrl: '' }));
                };
                reader.readAsDataURL(f);
            };
            input.click();
        } catch (e) { cb(''); }
    }
    """,
)
private external fun lickPickImageJs(cb: (String) -> Unit)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickBannerDirHint() {
        try {
            var p = decodeURIComponent(window.location.pathname || '');
            var m = p.match(/\/(webroot|webui)(\/|$)/);
            return m ? m[1] : '';
        } catch (e) { return ''; }
    }
    """,
)
private external fun lickBannerDirHintJs(): String

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickHideLoading() {
        try { if (window.__lickFinish) { window.__lickFinish(); return; } } catch (e) {}
        var el = document.getElementById('loading');
        if (el) el.style.display = 'none';
    }
    """,
)
private external fun lickHideLoadingJs()

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickConsole(msg) {
        try { if (typeof console !== 'undefined' && console.log) console.log('[lick] ' + msg); } catch (e) {}
    }
    """,
)
private external fun lickConsoleJs(msg: String)

// ---------- Kotlin wrappers ----------

data class ExecResult(val code: Int, val stdout: String, val stderr: String) {
    val ok: Boolean get() = code == 0
}

internal suspend fun exec(cmd: String): ExecResult = suspendCancellableCoroutine { cont ->
    lickExecJs(cmd) { code, out, err ->
        if (cont.isActive) cont.resume(ExecResult(code, out, err))
    }
}

internal suspend fun execOk(cmd: String): String {
    val r = exec(cmd)
    return if (r.ok) r.stdout else ""
}

internal fun storeGet(key: String): String = lickStoreGetJs(key)
internal fun storeSet(key: String, value: String) = lickStoreSetJs(key, value)
internal fun storeRemove(key: String) = lickStoreRemoveJs(key)
internal fun hostAvailable(): Boolean = lickHostAvailableJs()
internal fun toast(msg: String) = lickToastJs(msg)
internal fun fullScreen(on: Boolean): Boolean = lickFullScreenJs(on)

@OptIn(ExperimentalWasmJsInterop::class)
@JsFun(
    """
    function lickFullscreenSupported() {
        try { return !!(window.ksu && typeof window.ksu.fullScreen === 'function'); }
        catch (e) { return false; }
    }
    """,
)
private external fun lickFullscreenSupportedJs(): Boolean

internal fun fullscreenSupported(): Boolean = lickFullscreenSupportedJs()
internal fun edgeToEdge() = lickEdgeToEdgeJs()
internal fun bannerDirHint(): String = lickBannerDirHintJs()
internal fun hideLoading() = lickHideLoadingJs()
internal fun consoleLog(msg: String) = lickConsoleJs(msg)

internal suspend fun fetchText(url: String): String? = suspendCancellableCoroutine { cont ->
    lickFetchTextJs(
        url,
        { ok -> if (cont.isActive) cont.resume(ok) },
        { err ->
            consoleLog("fetchText failed: $url -> $err")
            if (cont.isActive) cont.resume(null)
        },
    )
}

@OptIn(ExperimentalEncodingApi::class)
internal suspend fun fetchBytes(url: String): ByteArray? = suspendCancellableCoroutine { cont ->
    lickFetchBytesJs(
        url,
        { b64 ->
            if (cont.isActive) cont.resume(runCatching { Base64.decode(b64) }.getOrNull())
        },
        { err ->
            consoleLog("fetchBytes failed: $url -> $err")
            if (cont.isActive) cont.resume(null)
        },
    )
}

@OptIn(ExperimentalEncodingApi::class)
internal fun decodeBase64(b64: String): ByteArray? = runCatching { Base64.decode(b64) }.getOrNull()

internal suspend fun pmInfo(pkgsJson: String): String = suspendCancellableCoroutine { cont ->
    lickPmInfoJs(pkgsJson) { v -> if (cont.isActive) cont.resume(v) }
}

internal suspend fun pmIcon(pkg: String): String = suspendCancellableCoroutine { cont ->
    lickPmIconsJs(pkg) { v -> if (cont.isActive) cont.resume(v) }
}

internal suspend fun pickImage(): String = suspendCancellableCoroutine { cont ->
    lickPickImageJs { v -> if (cont.isActive) cont.resume(v) }
}
