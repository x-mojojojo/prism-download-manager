package dev.prism.manager

import android.content.Context
import android.content.Intent
import java.io.File

/** A link shared to Prism or opened with it: stored for the UI (`take_shared_url`) to pick up. */
internal object ShareBridge {
  fun capture(context: Context, intent: Intent?) {
    val url = extractUrl(intent) ?: return
    try {
      File(context.dataDir, "pending-share.txt").writeText(url)
    } catch (_: Exception) {
    }
  }

  private fun extractUrl(intent: Intent?): String? {
    if (intent == null) return null
    return when (intent.action) {
      Intent.ACTION_SEND -> {
        val text = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim() ?: return null
        Regex("(?:https?://|magnet:\\?|ftps?://)\\S+")
          .find(text)
          ?.value
          ?.trimEnd('.', ',', ')', ']', '>')
      }
      Intent.ACTION_VIEW -> intent.dataString?.takeIf { it.isNotBlank() }
      else -> null
    }
  }
}
