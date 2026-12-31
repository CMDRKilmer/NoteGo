import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

interface TauriConfig {
  app: {
    windows: Array<{ label: string }>;
    security: { csp: string; devCsp: string };
  };
}

interface Capability {
  windows: string[];
  permissions: string[];
}

function readJson<T>(relativePath: string): T {
  return JSON.parse(readFileSync(new URL(relativePath, import.meta.url), "utf8")) as T;
}

function directives(csp: string): Map<string, string> {
  const map = new Map<string, string>();
  for (const part of csp.split(";")) {
    const trimmed = part.trim();
    if (!trimmed) continue;
    const [name, ...sources] = trimmed.split(/\s+/);
    if (name) map.set(name, sources.join(" "));
  }
  return map;
}

describe("security baseline", () => {
  it("production CSP forbids inline/remote scripts and only allows notego-plugin frames", () => {
    const config = readJson<TauriConfig>("../src-tauri/tauri.conf.json");
    const csp = directives(config.app.security.csp);

    expect(csp.get("default-src")).toBe("'self'");
    expect(csp.get("script-src")).toBe("'self'");
    expect(csp.get("script-src")).not.toContain("unsafe-inline");
    expect(csp.get("frame-src")).toBe("notego-plugin:");
    expect(csp.get("object-src")).toBe("'none'");
    expect(config.app.security.devCsp.length).toBeGreaterThan(0);
    expect(config.app.windows.map((window) => window.label)).toEqual(["main"]);
  });

  it("capability only grants core:default to the main window", () => {
    const capability = readJson<Capability>("../src-tauri/capabilities/default.json");

    expect(capability.windows).toEqual(["main"]);
    expect(capability.permissions).toEqual(["core:default"]);
  });
});
