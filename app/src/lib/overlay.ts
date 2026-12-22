// Android has a single webview, so the desktop's separate windows (Add URL, Download File,
// details, …) become a stack of full-screen overlays over the main view instead.
import { create } from "zustand";
import { type Route, parseRoute } from "./route";

export const IS_ANDROID = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);

interface Entry {
  key: number;
  route: Route;
}

interface OverlayState {
  stack: Entry[];
  push: (route: Route) => void;
  /** Closes the top overlay, or the last one of that route name (window kind). */
  close: (name?: string) => void;
}

let nextKey = 1;
const same = (a: Route, b: Route) => JSON.stringify(a) === JSON.stringify(b);

export const useOverlay = create<OverlayState>((set) => ({
  stack: [],
  push: (route) =>
    set((s) => {
      const top = s.stack[s.stack.length - 1];
      if (top && same(top.route, route)) return s;
      return { stack: [...s.stack, { key: nextKey++, route }] };
    }),
  close: (name) =>
    set((s) => {
      if (!s.stack.length) return s;
      if (!name) return { stack: s.stack.slice(0, -1) };
      for (let i = s.stack.length - 1; i >= 0; i--) {
        if (s.stack[i].route.name === name) {
          return { stack: [...s.stack.slice(0, i), ...s.stack.slice(i + 1)] };
        }
      }
      return { stack: s.stack.slice(0, -1) };
    }),
}));

export const overlayOpen = () => useOverlay.getState().stack.length > 0;

const hex = (s: string) =>
  Array.from(new TextEncoder().encode(s))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");

/** `open_window`: opens the overlay on Android; returns false on desktop (call the backend). */
export function mobileWindow(kind: string, id?: string): boolean {
  if (!IS_ANDROID) return false;
  useOverlay.getState().push(parseRoute(id ? `#/${kind}/${id}` : `#/${kind}`));
  return true;
}

/** `open_details`: opens the details overlay on Android. */
export function mobileDetails(id: string): boolean {
  return mobileWindow("details", id);
}

/** `open_tools`: same route encoding as `windows::open_tools` in Rust. */
export function mobileTools(request: { tab?: string; paths?: unknown }): boolean {
  if (!IS_ANDROID) return false;
  const tab = request.tab === "shrink" ? "shrink" : "convert";
  const hasFiles = Array.isArray(request.paths) && request.paths.length > 0;
  const hash = hasFiles ? `#/tools/${tab}/${hex(JSON.stringify(request))}` : `#/tools/${tab}`;
  useOverlay.getState().push(parseRoute(hash));
  return true;
}

/** `open_send`: same route encoding as `windows::open_send`. */
export function mobileSend(paths: string[]): boolean {
  if (!IS_ANDROID) return false;
  const hash = paths.length ? `#/send/${hex(JSON.stringify({ paths }))}` : "#/send";
  useOverlay.getState().push(parseRoute(hash));
  return true;
}
