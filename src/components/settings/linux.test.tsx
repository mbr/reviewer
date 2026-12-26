/** Linux desktop behavior as seen in the WebKitGTK webview. */
import { renderToStaticMarkup } from "react-dom/server";
import { afterAll, expect, it, vi } from "vitest";
import { setAccessStatus } from "../../lib/githubAccess";
import { isCommand } from "../../lib/keys";
import { CODEX_CONFIG, FILE_MANAGER } from "../../lib/platformCopy";
import { GitHubAccessControls } from "../github/GitHubAccessSettings";
import { TitleBar } from "../titleBar";
import AboutSection from "./AboutSection";
import { shellQuote } from "./shellQuote";

vi.hoisted(() => {
  vi.stubGlobal("navigator", { userAgent: "Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/605.1.15" });
});
afterAll(() => vi.unstubAllGlobals());

it("uses Ctrl shortcuts and leaves dragging to the native title bar", () => {
  const header = renderToStaticMarkup(
    <TitleBar sidebarCollapsed={false} onToggleSidebar={vi.fn()} onSlot={vi.fn()} />,
  );
  expect(header).toContain("Hide sidebar (Ctrl+Shift+S)");
  expect(header).not.toContain("data-tauri-drag-region");
  expect(isCommand({ ctrlKey: true, metaKey: false, shiftKey: false, altKey: false })).toBe(true);
});

it("uses the desktop file manager and POSIX paths in setup instructions", () => {
  expect(FILE_MANAGER).toBe("File Manager");
  expect(CODEX_CONFIG).toBe("~/.codex/config.toml");
  expect(shellQuote("/home/user/My $Apps/reviewer")).toBe("'/home/user/My $Apps/reviewer'");
});

it("reports Secret Service failures without disabling the GitHub CLI", () => {
  setAccessStatus({
    mode: "pat",
    readOnly: false,
    token: { set: false, last4: null, error: "The keyring is locked." },
  });
  const settings = renderToStaticMarkup(<GitHubAccessControls initialStatus={null} />);
  expect(settings).toContain("desktop keyring via Secret Service");
  expect(settings).toContain("The keyring is locked.");
  expect(settings).toMatch(/<input (?![^>]*disabled)[^>]*value="gh"[^>]*>/);
});

it("shows the version without manual or automatic update options", () => {
  const about = renderToStaticMarkup(<AboutSection />);
  expect(about).toContain("Version");
  expect(about).not.toMatch(/check for updates/i);
});
