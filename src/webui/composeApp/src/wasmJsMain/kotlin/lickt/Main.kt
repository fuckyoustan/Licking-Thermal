package lickt

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    ComposeViewport(
        viewportContainerId = "composeApp",
        configure = { enableBrowserWindowInsets = true },
    ) {
        LaunchedEffect(Unit) {
            withFrameNanos { }
            hideLoading()
        }
        App()
    }
}
