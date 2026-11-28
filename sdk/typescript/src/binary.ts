import { createRequire } from "node:module";
import path from "node:path";

const require = createRequire(import.meta.url);

const PLATFORM_PACKAGES: Record<string, string> = {
  "linux-x64": "@shuriken.invalid/shuriken-linux-x64",
  "linux-arm64": "@shuriken.invalid/shuriken-linux-arm64",
  "darwin-x64": "@shuriken.invalid/shuriken-darwin-x64",
  "darwin-arm64": "@shuriken.invalid/shuriken-darwin-arm64",
  "win32-x64": "@shuriken.invalid/shuriken-win32-x64",
  "win32-arm64": "@shuriken.invalid/shuriken-win32-arm64",
};

/** The optional npm package containing the runtime for this machine. */
export function platformBinaryPackage(
  platform = process.platform,
  arch = process.arch,
): string | undefined {
  return PLATFORM_PACKAGES[`${platform}-${arch}`];
}

/**
 * Resolve the shuriken executable installed as an optional platform dependency.
 * Returns undefined on unsupported platforms or when optional dependencies
 * were deliberately omitted, allowing launch() to fall back to PATH.
 */
export function bundledShurikenBinary(): string | undefined {
  const packageName = platformBinaryPackage();
  if (!packageName) return undefined;
  try {
    const manifest = require.resolve(`${packageName}/package.json`);
    return path.join(path.dirname(manifest), "bin", process.platform === "win32" ? "shuriken.exe" : "shuriken");
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "MODULE_NOT_FOUND") return undefined;
    throw error;
  }
}
