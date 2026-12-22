package dev.prism.manager

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * Typed links, e.g. Firefox's "Download file with:" chooser. Kept on its own activity because
 * Firefox treats apps with a plain http/https VIEW filter as browsers and leaves them out of
 * the downloader list when the same activity also handles typed links.
 */
class DownloadActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    ShareBridge.capture(this, intent)
    startActivity(
      Intent(this, MainActivity::class.java).apply {
        addFlags(
          Intent.FLAG_ACTIVITY_NEW_TASK or
            Intent.FLAG_ACTIVITY_CLEAR_TOP or
            Intent.FLAG_ACTIVITY_SINGLE_TOP
        )
        action = Intent.ACTION_MAIN
      }
    )
    finish()
  }
}
