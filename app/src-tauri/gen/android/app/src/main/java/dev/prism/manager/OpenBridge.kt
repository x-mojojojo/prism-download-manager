package dev.prism.manager

import android.content.Context
import android.content.Intent
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import java.io.File

/** Opens a downloaded file with another app via a FileProvider content URI. */
internal object OpenBridge {
  @JvmStatic
  fun open(context: Context, path: String): Boolean {
    val file = File(path)
    if (!file.exists()) return false
    // A multi-file torrent is a folder: open its largest file (usually the media).
    val target = if (file.isDirectory) {
      file.listFiles()?.filter { it.isFile }?.maxByOrNull { it.length() } ?: return false
    } else {
      file
    }
    val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", target)
    val mime = MimeTypeMap.getSingleton()
      .getMimeTypeFromExtension(target.extension.lowercase())
      ?: "application/octet-stream"
    val intent = Intent(Intent.ACTION_VIEW).apply {
      setDataAndType(uri, mime)
      addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
    }
    context.startActivity(intent)
    return true
  }
}
