/** The desktop platforms supported by Reviewer. */
export type Platform = "macos" | "windows" | "linux";

/** WebKitGTK reports X11/Linux, WKWebView reports Macintosh, and WebView2 reports Windows NT. */
const userAgent = typeof navigator === "undefined" ? "" : navigator.userAgent;
export const PLATFORM: Platform = /Linux|X11/i.test(userAgent)
  ? "linux"
  : /Mac/i.test(userAgent) ? "macos" : "windows";

/** Only macOS uses Command shortcuts and overlays traffic lights on the header. */
export const IS_MAC = PLATFORM === "macos";
/** Only Windows needs caption buttons in the webview. */
export const IS_WINDOWS = PLATFORM === "windows";
/** Linux uses the desktop's native title bar. */
export const IS_LINUX = PLATFORM === "linux";

/** Omit `data-tauri-drag-region` altogether on Linux: Tauri checks for its presence. */
export const DRAG_REGION = IS_LINUX ? undefined : true;

/** One Windows caption button's width (`windowControls.tsx`). */
const WINDOW_CONTROL_WIDTH = 46;

/** Set the platform and the room headers must reserve for caption buttons (`index.css`). */
export function installPlatformAttribute(): void {
  const root = document.documentElement;
  root.dataset.platform = IS_MAC ? "mac" : PLATFORM;
  const width = IS_WINDOWS ? 3 * WINDOW_CONTROL_WIDTH : 0;
  root.style.setProperty("--window-controls-width", `${width}px`);
}
