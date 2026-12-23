import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import test from "node:test";
import { fileURLToPath } from "node:url";

test("Marsa lockups, palette exports and platform icons match their inventories", () => {
  const exporter = fileURLToPath(new URL("../../assets/brand/export.mjs", import.meta.url));
  execFileSync(process.execPath, [exporter, "--check"]);
});

const asset = path => readFileSync(new URL("../../assets/brand/" + path, import.meta.url));

test("status keeps each outlined name still and changes only the ray", () => {
  for (const lang of ["ar", "en"]) {
    const source = asset(`wordmark-${lang}.svg`).toString();
    for (const theme of ["light", "dark"]) {
      const key = `${lang}-${theme}`;
      const color = theme === "light" ? "#08152A" : "#FFFFFF";
      const outline = source.match(/<path [^>]+\/>/)[0].replace("#08152A", color);
      const name = asset(`status/desktop/name/${key}.svg`).toString();
      assert(name.includes(outline));
      assert.match(name, /viewBox="0 0 84 44"/);
      assert.doesNotMatch(name, /<text|<animate|font-family/);
      const raster = asset(`status/desktop/name/${key}@2x.png`);
      assert.deepEqual([raster.readUInt32BE(16), raster.readUInt32BE(20)], [168, 88]);
      const logo = state => asset(`status/web/${key}-${state}.svg`).toString();
      const [running, rest, stopped] = ["running", "rest", "stopped"].map(logo);
      for (const svg of [running, rest, stopped]) {
        assert(svg.includes(outline));
        assert.doesNotMatch(svg, /<text|font-family|<script/);
        assert.match(svg, /viewBox="0 0 136 44"/);
      }
      assert.match(running, /<animate attributeName="d" dur="3400ms"/);
      assert.equal(running.replaceAll(/<animate [^>]+\/>/g, ""), rest);
      assert.equal(rest.replaceAll("#FE7550", "#909090").replaceAll("#FECC8B", "#BFBFBF")
        .replaceAll('<ellipse fill="#08152A"', '<ellipse fill="#353535"'), stopped);
    }
  }
});

test("Manta WebP loops for 3.4 seconds and matches the two still canvases", () => {
  for (const [dir, width, height, frames] of [
    ["desktop/expanded", 104, 88, 40],
    ["desktop/compact", 88, 88, 40],
    ["desktop/small", 64, 64, 40],
    ["web", 520, 440, 85],
  ]) {
    const mark = suffix => asset(`status/${dir}/manta-${suffix}`);
    for (const state of ["rest", "stopped"]) {
      const png = mark(state + ".png");
      assert.equal(png.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
      assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20), png[25]], [width, height, 6]);
    }
    const webp = mark("running.webp");
    assert.equal(webp.toString("ascii", 8, 16), "WEBPVP8X");
    assert.equal(webp.readUIntLE(24, 3) + 1, width);
    assert.equal(webp.readUIntLE(27, 3) + 1, height);
    let loops;
    const delays = [];
    // Read only the outer RIFF chunks. Every payload has even byte alignment.
    for (let at = 12; at < webp.length;) {
      const kind = webp.toString("ascii", at, at + 4);
      const size = webp.readUInt32LE(at + 4);
      if (kind === "ANIM") loops = webp.readUInt16LE(at + 12);
      if (kind === "ANMF") delays.push(webp.readUIntLE(at + 20, 3));
      at += 8 + size + (size % 2);
    }
    assert.equal(loops, 0);
    assert.deepEqual(delays, Array(frames).fill(3400 / frames));
  }
});
