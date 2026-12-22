# Add project specific ProGuard rules here.
# You can control the set of applied configuration files using the
# proguardFiles setting in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# If your project uses WebView with JS, uncomment the following
# and specify the fully qualified class name to the JavaScript interface
# class:
#-keepclassmembers class fqcn.of.javascript.interface.for.webview {
#   public *;
#}

# Uncomment this to preserve the line number information for
# debugging stack traces.
#-keepattributes SourceFile,LineNumberTable

# If you keep the line number information, uncomment this to
# hide the original source file name.
#-renamesourcefileattribute SourceFile

# Classes looked up by name at runtime: JNI bridges (OpenBridge), Tauri's Kotlin plugins
# (path, opener, notification…) and rustls-platform-verifier's trust-store helper.
-keep class dev.prism.manager.** { *; }
-keep class app.tauri.** { *; }
-keep class org.rustls.** { *; }
-dontwarn org.rustls.**