import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const committedPath = resolve(root, "src/bindings.ts");
const targetDir = resolve(root, "target");
mkdirSync(targetDir, { recursive: true });
const tempDir = mkdtempSync(join(targetDir, "bindings-check-"));
const generatedPath = join(tempDir, "bindings.ts");

try {
  const result = spawnSync(
    "cargo",
    ["run", "--quiet", "-p", "notego-desktop", "--bin", "export_bindings", "--", generatedPath],
    { cwd: root, stdio: "inherit" },
  );
  if (result.status !== 0) {
    process.exitCode = result.status ?? 1;
  } else {
    const committed = readFileSync(committedPath, "utf8");
    const generated = readFileSync(generatedPath, "utf8");
    if (committed !== generated) {
      console.error("src/bindings.ts is out of date. Run: pnpm bindings:gen");
      process.exitCode = 1;
    } else {
      console.log("src/bindings.ts is up to date.");
    }
  }
} finally {
  rmSync(tempDir, { recursive: true, force: true });
}
