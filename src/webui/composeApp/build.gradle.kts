plugins {
    kotlin("multiplatform")
    id("org.jetbrains.kotlin.plugin.compose")
    id("org.jetbrains.compose")
    kotlin("plugin.serialization")
}

kotlin {
    wasmJs {
        outputModuleName = "composeApp"
        browser {
            commonWebpackConfig {
                outputFileName = "composeApp.js"
            }
        }
        binaries.executable()
    }

    sourceSets {
        val wasmJsMain by getting {
            dependencies {
                implementation(compose.runtime)
                implementation(compose.foundation)
                implementation(compose.ui)
                implementation(compose.components.resources)
                implementation("top.yukonga.miuix.kmp:miuix-ui:0.9.5-rc06")
                implementation("top.yukonga.miuix.kmp:miuix-glass:0.9.5-rc06")
                implementation("top.yukonga.miuix.kmp:miuix-preference:0.9.5-rc06")
                implementation("top.yukonga.miuix.kmp:miuix-icons-symbol:0.9.5-rc06")
                implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
                implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.2")
            }
        }
    }
}
