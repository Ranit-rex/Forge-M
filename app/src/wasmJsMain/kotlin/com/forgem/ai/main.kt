package com.forgem.ai.shared

import androidx.compose.ui.window.ComposeViewport
import kotlinx.browser.document

fun main() {
    ComposeViewport(document.body!!) {
        ForgeApp()
    }
}
