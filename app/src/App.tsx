import { MotionConfig } from "motion/react";
import { lazy, Suspense, useEffect, useState } from "react";
import { MenuHost } from "./components/MenuHost";
import { ToastHost } from "./components/ToastHost";
import { TooltipHost } from "./components/TooltipHost";
import { setCalendar, setLanguage, t } from "./lib/i18n";
import { applyPreviewParams } from "./lib/previewParams";
import { type Route, parseRoute } from "./lib/route";
import { patchSettings } from "./lib/actions";
import { setSharedUrl } from "./lib/share";
import { IS_ANDROID, useOverlay } from "./lib/overlay";
import { api, inTauri } from "./lib/api";
import { watchAsleep } from "./lib/asleep";
import { useApp } from "./lib/store";
import { isActive } from "./lib/store";
import { attempt } from "./lib/ui";
import { stepScale } from "./lib/zoom";
import { MainWindow } from "./views/MainWindow";

// Secondary windows are separate webviews; each only loads its own chunk.
const CaptureWindow = lazy(() => import("./windows/CaptureWindow"));
const AddUrlWindow = lazy(() => import("./windows/AddUrlWindow"));
const BatchWindow = lazy(() => import("./windows/BatchWindow"));
const VideoWindow = lazy(() => import("./windows/VideoWindow"));
const TorrentWindow = lazy(() => import("./windows/TorrentWindow"));
const ModelWindow = lazy(() => import("./windows/ModelWindow"));
const ToolsWindow = lazy(() => import("./windows/ToolsWindow"));
const SendWindow = lazy(() => import("./windows/SendWindow"));
const CompleteWindow = lazy(() => import("./windows/CompleteWindow"));
const DetailsWindow = lazy(() => import("./windows/DetailsWindow"));
const MiniWindow = lazy(() => import("./windows/MiniWindow"));
const DropzoneWindow = lazy(() => import("./windows/DropzoneWindow"));

function View({ route }: { route: Route }) {
  switch (route.name) {
    case "main":
      return <MainWindow />;
    case "capture":
      return <CaptureWindow id={route.id} />;
    case "addurl":
      return <AddUrlWindow />;
    case "batch":
      return <BatchWindow id={route.id} />;
    case "video":
      return <VideoWindow id={route.id} />;
    case "torrent":
      return <TorrentWindow source={route.source} />;
    case "torrentfiles":
      return <TorrentWindow itemId={route.id} />;
    case "model":
      return <ModelWindow source={route.source} />;
    case "tools":
      return <ToolsWindow request={route.request} />;
    case "send":
      return <SendWindow route={{ paths: route.paths }} />;
    case "complete":
      return <CompleteWindow id={route.id} />;
    case "details":
      return <DetailsWindow id={route.id} />;
    case "progress":
      return <DetailsWindow id={route.id} simple />;
    case "mini":
      return <MiniWindow />;
    case "dropzone":
      return <DropzoneWindow />;
  }
}

/** Ctrl+plus, Ctrl+minus and Ctrl+0 change the interface size (#86) from any window, as they
 *  zoom a page in a browser. The keys' place counts too: on a Czech keyboard Ctrl+0 types "é". */
function useZoomKeys() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      const dir =
        e.key === "+" || e.key === "=" || e.code === "NumpadAdd"
          ? 1
          : e.key === "-" || e.code === "NumpadSubtract"
            ? -1
            : e.key === "0" || e.code === "Digit0" || e.code === "Numpad0"
              ? 0
              : null;
      const settings = useApp.getState().settings;
      if (dir === null || !settings) return;
      e.preventDefault();
      const now = settings.appearance.uiScale ?? 100;
      const next = stepScale(now, dir);
      if (next !== now) void patchSettings({ appearance: { uiScale: next } });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}

export function App() {
  const [route, setRoute] = useState(() => parseRoute(location.hash));
  const overlay = useOverlay((s) => s.stack[s.stack.length - 1]);
  const ready = useApp((s) => s.ready);
  const anyActive = useApp((s) => Object.values(s.items).some((i) => isActive(i.status)));
  // Lightweight mode (#396) reduces motion too.
  const reduced = useApp((s) => (s.settings?.appearance.lightweight ? "reduced" : s.settings?.appearance.motion));
  // Set before the views render; changing the language or calendar remounts them in the new one.
  const lang = setLanguage(useApp((s) => s.settings?.general.language));
  const cal = setCalendar(useApp((s) => s.settings?.general.calendar));
  useZoomKeys();

  useEffect(() => {
    const on = () => setRoute(parseRoute(location.hash));
    window.addEventListener("hashchange", on);
    watchAsleep();
    void attempt(useApp.getState().init(), t("Prism could not start")).then(applyPreviewParams);
    return () => window.removeEventListener("hashchange", on);
  }, []);

  // Android: the backend asks for a dialog (capture, batch, video, complete, torrent, model…)
  // and the single webview opens it as an overlay.
  useEffect(() => {
    if (!inTauri || !IS_ANDROID) return;
    let unlisten: (() => void) | undefined;
    void import("@tauri-apps/api/event")
      .then(({ listen }) =>
        listen<string>("open-window", (e) => {
          useOverlay.getState().push(parseRoute(e.payload));
        }),
      )
      .then((f) => {
        unlisten = f;
      });
    return () => unlisten?.();
  }, []);

  useEffect(() => {
    document.documentElement.dataset.window = overlay?.route.name ?? route.name;
  }, [route.name, overlay?.route.name]);

  // Android: a foreground service keeps the process alive while downloads are active.
  useEffect(() => {
    if (!inTauri || !IS_ANDROID || !ready) return;
    void api.setBackgroundActive(anyActive).catch(() => {});
  }, [anyActive, ready]);

  // Android: a link shared to Prism (share sheet) or opened with it (VIEW) opens Add URL.
  useEffect(() => {
    if (!inTauri || !IS_ANDROID || !ready) return;
    const check = () => {
      void api
        .takeSharedUrl()
        .then((url) => {
          if (!url) return;
          setSharedUrl(url);
          useOverlay.getState().push({ name: "addurl" });
        })
        .catch(() => {});
    };
    check();
    const onVisible = () => document.visibilityState === "visible" && check();
    window.addEventListener("focus", check);
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.removeEventListener("focus", check);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [ready]);

  // The tray menu and notifications follow the language the main window uses.
  useEffect(() => {
    if (ready && route.name === "main") void api.setUiLanguage(lang).catch(() => {});
  }, [ready, route.name, lang]);

  return (
    <MotionConfig reducedMotion={reduced === "reduced" ? "always" : reduced === "full" ? "never" : "user"}>
      {ready && (
        <Suspense fallback={null}>
          <View key={`${lang}-${cal}`} route={route} />
        </Suspense>
      )}
      {ready && overlay && (
        <div className="android-overlay" role="dialog" aria-modal="true">
          <div className="android-overlay__card">
            <Suspense fallback={null}>
              <View key={`${lang}-${cal}-${overlay.key}`} route={overlay.route} />
            </Suspense>
          </div>
        </div>
      )}
      <TooltipHost />
      <MenuHost />
      <ToastHost />
    </MotionConfig>
  );
}
