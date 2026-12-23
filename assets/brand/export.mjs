// Regenerate on demand. The app only reads the compiled assets.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { exportStatus } from "./status/export.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const write = process.argv[2] === "--write";
assert(write || process.argv[2] === "--check", "Use --write or --check");
// Resolve the export tool before writing any files. Checks use only Node.
const sharp = write ? createRequire(import.meta.url)("sharp") : null;
const sums = new Map();
const read = (file) => readFileSync(join(root, file));
function output(file, data) {
  const target = join(root, file);
  const bytes = Buffer.from(data);
  if (write) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, bytes);
  } else {
    assert(read(file).equals(bytes), `Stale ${file}. Run node assets/brand/export.mjs --write`);
  }
  sums.set(file, createHash("sha256").update(bytes).digest("hex"));
  return bytes;
}

function source(name) {
  const file = "brand/" + name;
  const bytes = read(file);
  sums.set(file, createHash("sha256").update(bytes).digest("hex"));
  return bytes.toString();
}

const palette = JSON.parse(source("colors.json"));
const { ink, coral, apricot } = palette.brand;
const symbol = source("manta.svg");
for (const color of [ink, coral, apricot]) assert(symbol.includes(`fill="${color}"`));
const words = { en: source("wordmark-en.svg"), ar: source("wordmark-ar.svg") };
const artwork = (svg) => svg.split("</title>")[1].split("</svg>")[0].trim();
const ray = artwork(symbol);
const word = (lang, color) => artwork(words[lang]).replace(ink, color);

function svg(width, height, title, art) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">
  <title>${title}</title>
  ${art}
</svg>\n`;
}

// Center the unmirrored, unsquashed mark in a slot of the given width.
function mark(x, y, width, art = ray) {
  const scale = (width / 1069).toFixed(7);
  return `<g transform="translate(${x} ${y}) scale(${scale}) translate(-626.5 -564.5)">${art}</g>`;
}

// The optional rasterizer is only used to publish a new export set.
function png(file, art, width, height = width) {
  const bytes = write ? execFileSync("inkscape", [
    "--pipe", "--export-type=png", "--export-filename=-", `--export-width=${width}`,
  ], { input: art, stdio: ["pipe", "pipe", "pipe"], maxBuffer: 8 * 1024 * 1024 }) : read(file);
  assert.equal(bytes.subarray(0, 8).toString("hex"), "89504e470d0a1a0a", file);
  assert.equal(bytes.readUInt32BE(16), width, file);
  assert.equal(bytes.readUInt32BE(20), height, file);
  assert.equal(bytes[25], 6, `${file} must be RGBA`);
  return output(file, bytes);
}

function css(group, prefix = "") {
  return Object.entries(group).map(([key, value]) =>
    `  --marsa-${prefix}${key}: ${value};`).join("\n");
}
output("brand/colors.css", `/* Generated from colors.json. */
:root {
${css(palette.brand, "brand-")}
}
:root, [data-theme="light"] {
${css(palette.light)}
}
[data-theme="dark"] {
${css(palette.dark)}
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
${css(palette.dark).replace(/^/gm, "  ")}
  }
}
`);

const swatches = Object.entries(palette.brand).map(([label, fill], i) => {
  const text = fill === ink ? "#FFFFFF" : ink;
  return `<g transform="translate(${i * 308} 0)">
    <rect width="296" height="108" rx="12" fill="${fill}"/>
    <g fill="${text}">
      <text x="24" y="43" font-family="sans-serif" font-weight="600" font-size="21">${label[0].toUpperCase() + label.slice(1)}</text>
      <text x="24" y="79" font-family="monospace" font-size="20">${fill}</text>
    </g>
  </g>`;
});
output("brand/palette.svg", svg(912, 108, "Coral, Apricot and Ink", swatches.join("\n  ")));

png("brand/manta.png", symbol, 1069, 547);
const body = ray.match(/id="body"[^>]* d="([^"]+)"/)[1];
function singleInk(fill, rx, ry) {
  const eyes = [551.5, 701.5].map(x =>
    `M${x - rx} 451a${rx} ${ry} 0 1 0 ${rx * 2} 0a${rx} ${ry} 0 1 0 -${rx * 2} 0Z`);
  return `<path fill="${fill}" fill-rule="evenodd" d="${body}${eyes.join("")}"/>`;
}
for (const [name, fill] of [["ink", ink], ["white", "#FFFFFF"]]) {
  output(`brand/manta-${name}.svg`, svg(1069, 547, "Marsa", mark(534.5, 273.5, 1069, singleInk(fill, 16, 30))));
}

const layouts = [];
for (const mode of ["light", "dark"]) {
  const color = mode === "light" ? ink : "#FFFFFF";
  const bilingual = svg(1100, 780, "Marsa · مرسى", `${mark(550, 300, 1069)}
  <g transform="translate(-78 -279)">${word("en", color)}
  ${word("ar", color)}</g>`);
  output(`brand/logo/bilingual-${mode}.svg`, bilingual);
  png(`brand/logo/bilingual-${mode}.png`, bilingual, 1100, 780);

  for (const lang of ["en", "ar"]) {
    const en = lang === "en";
    const title = en ? "Marsa" : "مرسى";
    const symbol = art => mark(en ? 163 : 685, 105, 294, art);
    const name = `<g transform="translate(${en ? "221 -836" : "-633 -865"})">${word(lang, color)}</g>`;
    const horizontal = svg(848, 210, title, `${symbol()}\n  ${name}`);
    layouts.push({
      key: `${lang}-${mode}`, en, dark: mode === "dark", title, symbol, name,
      wordmark: words[lang].replaceAll(ink, color),
    });
    output(`brand/logo/${lang}-${mode}.svg`, horizontal);
    png(`brand/logo/${lang}-${mode}.png`, horizontal, 848, 210);
    const tile = svg(960, 340, en ? "Marsa" : "مرسى",
      `<rect width="960" height="340" fill="${palette[mode].surface}"/>
  <g transform="translate(56 65)">${artwork(horizontal)}</g>`);
    png(`brand/proofs/${lang}-${mode}.png`, tile, 960, 340);
  }
  if (mode === "dark") {
    const card = svg(1280, 640, "Marsa · مرسى", `<rect width="1280" height="640" fill="${ink}"/>
  <g transform="translate(310 86) scale(.6)">${artwork(bilingual)}</g>`);
    png("brand/social.png", card, 1280, 640);
  }
}

// Wider eye apertures keep the face legible at small sizes.
const small = ray.replaceAll('rx="15.5" ry="29.5"', 'rx="29" ry="44"');
const tiny = ray.replaceAll('rx="15.5" ry="29.5"', 'rx="42" ry="56"');
const icon = (width, radius, art, inset) => svg(1024, 1024, "Marsa",
  `<rect x="${inset}" y="${inset}" width="${1024 - inset * 2}" height="${1024 - inset * 2}" rx="${radius}" fill="${ink}"/>
  ${mark(512, 512, width, art)}`);
const app = icon(748, 206, ray, 68);
const compact = icon(884, 224, small, 16);
const favicon = icon(940, 226, tiny, 0);
output("icons/app.svg", app);
output("icons/web/favicon.svg", favicon);
const sizes = new Map();
for (const size of [16, 20, 24, 32, 40, 48, 64, 96, 128, 192, 256, 512, 1024]) {
  const art = size <= 20 ? favicon : size <= 64 ? compact : app;
  sizes.set(size, png(`icons/png/marsa-${size}.png`, art, size));
}

// Transparent UI mark fits a square image slot. Tray templates use alpha only.
png("ui/manta.png", svg(128, 128, "Marsa", mark(64, 64, 126, small)), 128);
const tray = svg(22, 18, "Marsa", mark(11, 9, 21, singleInk("#000000", 39, 53)));
output("icons/tray/MarsaTemplate.svg", tray);
png("icons/tray/MarsaTemplate.png", tray, 22, 18);
png("icons/tray/MarsaTemplate@2x.png", tray, 44, 36);
png("icons/web/apple-touch-icon.png", icon(828, 0, ray, 0), 180);
png("icons/web/maskable-512.png", icon(692, 0, ray, 0), 512);
output("icons/web/site.webmanifest", JSON.stringify({
  name: "Marsa", short_name: "Marsa", theme_color: ink, background_color: ink,
  icons: [
    ...[192, 512].map(size => ({
      src: `../png/marsa-${size}.png`, sizes: `${size}x${size}`, type: "image/png",
    })),
    { src: "maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
  ],
}, null, 2) + "\n");

// PNG payloads share exactly the pixels of the standalone icon exports.
function chunk(id, bytes) {
  const header = Buffer.alloc(8);
  header.write(id);
  header.writeUInt32BE(8 + bytes.length, 4);
  return Buffer.concat([header, bytes]);
}
const mac = { icp4: 16, ic11: 32, icp5: 32, ic12: 64, ic07: 128,
  ic13: 256, ic08: 256, ic14: 512, ic09: 512, ic10: 1024 };
const frames = Object.entries(mac).map(([id, size]) => chunk(id, sizes.get(size)));
output("icons/Marsa.icns", chunk("icns", Buffer.concat(frames)));

function ico(dimensions) {
  const header = Buffer.alloc(6 + 16 * dimensions.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(dimensions.length, 4);
  const frames = [header];
  let offset = header.length;
  for (const [i, size] of dimensions.entries()) {
    const at = 6 + 16 * i;
    const image = sizes.get(size);
    header[at] = header[at + 1] = size === 256 ? 0 : size;
    header.writeUInt16LE(1, at + 4);
    header.writeUInt16LE(32, at + 6);
    header.writeUInt32LE(image.length, at + 8);
    header.writeUInt32LE(offset, at + 12);
    frames.push(image);
    offset += image.length;
  }
  return Buffer.concat(frames);
}
output("icons/Marsa.ico", ico([16, 20, 24, 32, 40, 48, 64, 96, 128, 256]));
output("icons/web/favicon.ico", ico([16, 32, 48]));

await exportStatus({ sharp, output, read, layouts, palette });

for (const dir of ["icons", "brand"]) {
  const inventory = [...sums.keys()].sort()
    .filter(file => dir === "icons" ? file.startsWith("icons/") : !file.startsWith("icons/"))
    .map(file => `${sums.get(file)}  ${file.startsWith(dir + "/") ? file.slice(dir.length + 1) : "../" + file}\n`);
  output(`${dir}/SHA256SUMS`, inventory.join(""));
}
console.log(`${write ? "Exported" : "Checked"} ${sums.size} Marsa assets and inventories.`);
