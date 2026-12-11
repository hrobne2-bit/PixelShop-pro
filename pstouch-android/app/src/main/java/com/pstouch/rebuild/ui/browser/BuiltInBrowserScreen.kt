package com.pstouch.rebuild.ui.browser

import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.pstouch.rebuild.ui.theme.LocalOklchColors

/** Built-in Browser with real Android WebView for downloading & importing assets (DESIGN.md §18). */
@Composable
fun BuiltInBrowserScreen(
    onBack: () -> Unit = {},
    onImportUrl: (String) -> Unit = {},
) {
    val colors = LocalOklchColors.current
    var currentUrl by remember { mutableStateOf("https://unsplash.com") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.bgCanvas)
            .systemBarsPadding(),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(52.dp)
                .background(colors.bgSurface)
                .padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                "Close",
                color = colors.textDim,
                fontSize = 14.sp,
                modifier = Modifier.clickable(onClick = onBack).padding(8.dp),
            )
            Text(currentUrl, color = colors.text, fontSize = 13.sp, maxLines = 1)
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(16.dp))
                    .background(colors.accent)
                    .clickable { onImportUrl(currentUrl) }
                    .padding(horizontal = 12.dp, vertical = 6.dp),
            ) {
                Text("Import", color = colors.bgCanvas, fontSize = 12.sp)
            }
        }
        AndroidView(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            factory = { context ->
                WebView(context).apply {
                    settings.javaScriptEnabled = true
                    webViewClient = object : WebViewClient() {
                        override fun onPageFinished(view: WebView?, url: String?) {
                            if (url != null) currentUrl = url
                        }
                    }
                    loadUrl(currentUrl)
                }
            },
        )
    }
}
