package io.github.pr0xcity.strevo

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

private const val LARGEST_TEXT = 1.15f

class MainActivity : TauriActivity() {
  private var top = 0
  private var page: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    val dark = SystemBarStyle.dark(Color.TRANSPARENT)
    enableEdgeToEdge(dark, dark)
    super.onCreate(savedInstanceState)
    val v = findViewById<View>(android.R.id.content)
    v.setBackgroundColor(Color.BLACK)
    ViewCompat.setOnApplyWindowInsetsListener(v) { x, i ->
      val bars = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      val b = i.getInsets(bars)
      val k = i.getInsets(WindowInsetsCompat.Type.ime())
      top = b.top
      x.setPadding(b.left, 0, b.right, maxOf(b.bottom, k.bottom))
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.setBackgroundColor(Color.BLACK)
    webView.isVerticalScrollBarEnabled = false
    page = webView
    fitText(resources.configuration)
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    fitText(newConfig)
  }

  private fun fitText(c: Configuration) {
    page?.settings?.textZoom = (minOf(c.fontScale, LARGEST_TEXT) * 100).toInt()
  }

  fun topInset(): Double = (top / resources.displayMetrics.density).toDouble()
}
