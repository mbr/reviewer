import { afterEach, describe, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  vi.resetModules();
});

describe("desktop webviews", () => {
  it.each([
    ["Macintosh; Intel Mac OS X 10_15_7", "mac", "0px", true],
    ["Windows NT 10.0; Win64; x64", "windows", "138px", true],
    ["X11; Linux x86_64", "linux", "0px", false],
  ] as const)("configures window controls and updates for %s", async (system, platform, width, updates) => {
    vi.stubGlobal("navigator", { userAgent: `Mozilla/5.0 (${system}) AppleWebKit/605.1.15` });
    const root = { dataset: {}, style: { setProperty: vi.fn() } };
    vi.stubGlobal("document", { documentElement: root });
    const { installPlatformAttribute } = await import("./platform");
    installPlatformAttribute();
    expect(root.dataset).toEqual({ platform });
    expect(root.style.setProperty).toHaveBeenCalledWith("--window-controls-width", width);

    const { core } = await import("./core");
    const check = vi.spyOn(core, "checkForUpdate").mockResolvedValue(null);
    const { checkForUpdate } = await import("../components/updates/store");
    await checkForUpdate();
    expect(check).toHaveBeenCalledTimes(updates ? 1 : 0);
  });
});
