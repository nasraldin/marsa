import { execFileSync } from "node:child_process";
import test from "node:test";
import { fileURLToPath } from "node:url";

test("Marsa lockups, palette exports and platform icons match their inventories", () => {
  const exporter = fileURLToPath(new URL("../../assets/brand/export.mjs", import.meta.url));
  execFileSync(process.execPath, [exporter, "--check"]);
});
