import { describe, expect, it } from "vitest";
import base from "../../src-tauri/tauri.conf.json";
import linux from "../../src-tauri/tauri.linux.conf.json";
import windows from "../../src-tauri/tauri.windows.conf.json";

// Tauri's JSON Merge Patch replaces `app.windows` whole. Each override must follow changes to
// the base window without copying the macOS title bar overlay.
describe("the main window configuration", () => {
  const { titleBarStyle, hiddenTitle, ...shared } = base.app.windows[0];

  it("overlays the native title bar on macOS", () => {
    expect(base.app.windows).toHaveLength(1);
    expect(titleBarStyle).toBe("Overlay");
    expect(hiddenTitle).toBe(true);
  });

  it("uses native decorations on Linux", () => {
    expect(linux.app.windows).toStrictEqual([{ ...shared, decorations: true }]);
  });

  it("uses custom controls and a shadow on Windows", () => {
    expect(windows.app.windows).toStrictEqual([{ ...shared, decorations: false, shadow: true }]);
  });
});
