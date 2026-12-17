package com.forgem.ai.shared

import android.app.Activity
import android.os.Build
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.platform.LocalView

@Composable
actual fun ApplySystemBars(dark: Boolean) {
    val view = LocalView.current
    SideEffect {
        val activity = view.context as? Activity ?: return@SideEffect
        val window = activity.window
        window.statusBarColor = if (dark) android.graphics.Color.BLACK else android.graphics.Color.WHITE
        window.navigationBarColor = if (dark) android.graphics.Color.BLACK else android.graphics.Color.WHITE

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val lightFlags = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            val appearance = if (dark) 0 else lightFlags
            window.insetsController?.setSystemBarsAppearance(appearance, lightFlags)
        } else {
            @Suppress("DEPRECATION")
            val lightFlags = android.view.View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or
                android.view.View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
            @Suppress("DEPRECATION")
            view.systemUiVisibility = if (dark) {
                view.systemUiVisibility and lightFlags.inv()
            } else {
                view.systemUiVisibility or lightFlags
            }
        }
    }
}
