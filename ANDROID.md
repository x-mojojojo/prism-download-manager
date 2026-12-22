# Prism for Android

An Android port of [Prism](../../README.md), built on the unchanged Rust core
(`prism-engine`, `prism-core`, `prism-video`, `prism-torrent`) with a Tauri 2 mobile shell
and the original React UI adapted for phones.

## What works

- Multi-segment HTTP/HTTPS downloads (probe, restart-safe resume, rate limiting)
- Torrents and magnet links (librqbit; DHT persistence kept in the app's own folder)
- System integration:
  - Share sheet target (`ACTION_SEND text/plain`) — "Share link" → Prism
  - Link handler (`ACTION_VIEW` http/https/ftp/ftps/magnet) — open links with Prism
  - Firefox "Download file with:" chooser entry (separate `DownloadActivity` with a
    wildcard MIME filter, so Firefox does not treat it as a browser)
- Foreground service (`dataSync`) keeps downloads running while the app is in the background
- Opening finished downloads with other apps via a `FileProvider` content URI
- Phone UI: off-canvas sidebar drawer, compact toolbar/title row, full-screen dialogs and
  sheets, tap-to-open rows, stacked overlays replacing desktop secondary windows
- Tools: "Pack into ZIP" works; video/audio conversion is disabled (no Android FFmpeg yet)

## Not yet

- FFmpeg/yt-dlp tooling (video downloads, conversion) — no Android builds bundled yet
- Clipboard monitor, tray, browser extension native messaging (desktop-only)
- Release builds for ABIs other than arm64-v8a are not produced yet
- Saving to public `Downloads/` via MediaStore/SAF (files go to the app's external
  `Android/data/dev.prism.manager/files/Download` folder)

## Building (arm64-v8a)

The build targets `arm64-v8a`, the ABI of essentially all modern Android phones (Android 7.0+
/ API 24+). It was developed and tested on a Pixel 7 Pro; other arm64 devices should work
the same.

Requirements:
- Rust (stable) with the `aarch64-linux-android` target
- Android SDK with platform 36 and build-tools 36, NDK 27.2.12479018
- JDK 17 (e.g. Temurin)
- Node.js + npm

Environment:

```sh
export JAVA_HOME=/path/to/jdk-17
export ANDROID_HOME=/path/to/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018
```

Install frontend dependencies and build the size-optimized release APK:

```sh
cd app
npm ci
npx tauri android build --apk --split-per-abi --target aarch64
```

The APK lands at
`app/src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release.apk`.
Install it with `adb install -r <apk>`.

The generated Gradle project lives in `app/src-tauri/gen/android` and is committed to
this repository. A debug build (`--debug --apk --target aarch64`) produces a much larger
unstripped universal APK (for development only).

Release builds are signed with `app/src-tauri/gen/android/prism-release.keystore` when
present (password `prismandroid`, alias `prism`, overridable with `PRISM_KEYSTORE_PASSWORD`,
`PRISM_KEY_ALIAS`, `PRISM_KEY_PASSWORD`), otherwise with the Android debug key. Replace
this key before distributing.

## Port notes

- Android has no XDG dirs: the shell points `PRISM_DATA_DIR` at the app sandbox and
  `PRISM_DOWNLOAD_DIR` at the app's external `Download` folder before `Core::start`.
- HTTPS uses Android's system trust store through `rustls-platform-verifier`, initialised
  from the JNI context. Its Kotlin component is kept by ProGuard rules, as are the app's
  JNI bridges and Tauri plugin classes.
- Native library is linked with 16 KiB page alignment (`build.rs`).
- Release profile is size-optimised (`opt-level = "z"`, full LTO, `codegen-units = 1`,
  `panic = "abort"`, `strip = true`): ~20 MB `.so`, ~22 MB APK.
- Secondary desktop windows are rendered as a stack of overlays in the single webview
  (`app/src/lib/overlay.ts`, `app/src-tauri/src/mobile.rs`), triggered by an `open-window`
  event from Rust.
