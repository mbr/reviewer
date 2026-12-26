import { describe, expect, it } from "vitest";
import cargoApp from "../../../src-tauri/Cargo.toml?raw";
import cargoMcp from "../../../crates/reviewer-mcp/Cargo.toml?raw";
import generated from "../../generated/third-party-licenses.json";
import { packagesFor, type LicensedPackage, type ThirdPartyLicenses } from "./licenses";

const DATA = generated as ThirdPartyLicenses;

function pkg(name: string, platforms: LicensedPackage["platforms"]): LicensedPackage {
  return { name, version: "1.0.0", ecosystem: "crate", platforms, license: "MIT", url: "", files: [] };
}

describe("packagesFor", () => {
  const all = [
    pkg("security-framework", ["macos"]),
    pkg("serde", ["linux", "macos", "windows"]),
    pkg("webkit2gtk", ["linux"]),
    pkg("uds_windows", ["windows"]),
  ];

  it("keeps what ships on the platform, in order", () => {
    expect(packagesFor(all, "macos").map((p) => p.name)).toEqual(["security-framework", "serde"]);
    expect(packagesFor(all, "windows").map((p) => p.name)).toEqual(["serde", "uds_windows"]);
    expect(packagesFor(all, "linux").map((p) => p.name)).toEqual(["serde", "webkit2gtk"]);
  });
});

/** Names in `[target.'cfg(windows)'.dependencies]` (not dev-dependencies) of a Cargo.toml. */
function windowsOnlyDependencies(toml: string): string[] {
  const names: string[] = [];
  let inTable = false;
  for (const line of toml.split(/\r?\n/)) {
    const header = line.match(/^\s*\[(.+)\]\s*$/);
    if (header) {
      inTable = header[1].replace(/\s/g, "") === "target.'cfg(windows)'.dependencies";
    } else if (inTable) {
      const name = line.match(/^\s*([\w-]+)\s*=/)?.[1];
      if (name) names.push(name);
    }
  }
  return names;
}

describe("the generated licenses", () => {
  const windows = packagesFor(DATA.packages, "windows");

  it("list every Windows-only Cargo dependency for Windows", () => {
    const names = [...windowsOnlyDependencies(cargoApp), ...windowsOnlyDependencies(cargoMcp)];
    expect(names).toContain("webview2-com");
    expect(names).toContain("uds_windows");
    for (const name of names) {
      expect(windows.some((p) => p.ecosystem === "crate" && p.name === name), name).toBe(true);
    }
  });

  it("keep Windows-only crates out of the macOS list and the reverse", () => {
    const mac = packagesFor(DATA.packages, "macos");
    expect(mac.some((p) => p.name === "uds_windows")).toBe(false);
    expect(windows.some((p) => p.name === "security-framework")).toBe(false);
  });

  it("include WebKitGTK and the Secret Service transport on Linux", () => {
    const names = packagesFor(DATA.packages, "linux").map((pkg) => pkg.name);
    expect(names).toContain("webkit2gtk");
    expect(names).toContain("dbus-secret-service");
    expect(names).not.toContain("webview2-com");
  });

  it("ship npm packages, SQLite and the standard library on all platforms", () => {
    for (const p of DATA.packages.filter((p) => p.ecosystem !== "crate")) {
      expect(p.platforms, p.name).toEqual(["linux", "macos", "windows"]);
    }
  });
});
