package com.pstouch.rebuild

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.*
import com.pstouch.rebuild.ui.browser.BuiltInBrowserScreen
import com.pstouch.rebuild.ui.editor.EditorScreen
import com.pstouch.rebuild.ui.settings.SettingsScreen
import com.pstouch.rebuild.ui.theme.PsTouchTheme

enum class AppScreen {
    Editor,
    Settings,
    Browser,
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            PsTouchTheme {
                var screen by remember { mutableStateOf(AppScreen.Editor) }
                when (screen) {
                    AppScreen.Editor -> EditorScreen(
                        documentTitle = "PixelShop Pro",
                        onBack = { screen = AppScreen.Settings },
                    )
                    AppScreen.Settings -> SettingsScreen(
                        onBack = { screen = AppScreen.Editor },
                        onOpenFontLibrary = { screen = AppScreen.Browser },
                    )
                    AppScreen.Browser -> BuiltInBrowserScreen(
                        onBack = { screen = AppScreen.Editor },
                    )
                }
            }
        }
    }
}
