// The app consumes the prebuilt files. Only an explicit export loads sharp.
import assert from "node:assert/strict";
import { duration, ray, slots, svg } from "./motion.mjs";

const states = ["running", "rest", "stopped"];
const scale = 136 / 848;
const inset = (44 - 210 * scale) / 2;
const fit = (x, art) => `<g transform="translate(${x} ${inset}) scale(${scale})">${art}</g>`;

function vector(width, height, box, title, art) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${box} 44">
  <title>${title}</title>
  ${art}
</svg>\n`;
}

function encode(sharp, frames, width, pageHeight) {
  return sharp(Buffer.concat(frames), {
    raw: { width, height: pageHeight * frames.length, pageHeight, channels: 4 },
  });
}

async function bitmaps(sharp, slot, count) {
  const { w, h } = slot;
  // Supersample the small silhouettes to keep the moving edge smooth.
  const density = 72 * (slot === slots.web ? 2 : 6);
  const frame = (t, stopped = false) => sharp(Buffer.from(svg(slot, t, stopped)), { density })
    .resize(w, h, { kernel: "lanczos3" }).ensureAlpha().raw().toBuffer();
  const frames = [];
  for (let i = 0; i < count; i++) frames.push(await frame(i / count));
  const png = (pixels) => encode(sharp, [pixels], w, h).png().toBuffer();
  return {
    running: await encode(sharp, frames, w, h)
      .webp({ lossless: true, effort: 4, loop: 0, delay: Array(count).fill(duration / count) }).toBuffer(),
    rest: await png(frames[0]),
    stopped: await png(await frame(0, true)),
  };
}

// Keep the review GIF out of the app. It shows one cycle and a stationary grey pose.
async function proof(sharp, layouts, palette) {
  const frames = [];
  const delay = [];
  const w = 880, h = 376;
  for (let i = 0; i <= 85; i++) {
    const manta = ray(slots.web, i / 85, i === 85);
    const cells = layouts.map(({ en, dark, symbol, name }) =>
      `<g transform="translate(${en ? 50 : 490} ${dark ? 227 : 39}) scale(2.5)">` +
      fit(0, symbol(manta) + name) + "</g>");
    const chart = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">
      <rect width="880" height="188" fill="${palette.light.surface}"/>
      <rect y="188" width="880" height="188" fill="${palette.dark.surface}"/>
      <path d="M440 48V140" stroke="#D9E1EC"/><path d="M440 236V328" stroke="#324055"/>
      ${cells.join("")}</svg>`;
    frames.push(await sharp(Buffer.from(chart), { density: 144 }).resize(w, h).ensureAlpha().raw().toBuffer());
    delay.push(i === 85 ? 1650 : duration / 85);
  }
  return encode(sharp, frames, w, h)
    .gif({ loop: 0, delay, effort: 6, dither: 0, colours: 256, interFrameMaxError: 0 }).toBuffer();
}

export async function exportStatus({ sharp, output, read, layouts, palette }) {
  const write = sharp !== null;
  const save = (file, bytes) => output("brand/status/" + file, bytes ?? read("brand/status/" + file));
  for (const [key, slot] of Object.entries(slots)) {
    const dir = key === "web" ? key : "desktop/" + key;
    const images = write ? await bitmaps(sharp, slot, key === "web" ? 85 : 40) : null;
    for (const state of states) {
      const ext = state === "running" ? "webp" : "png";
      save(`${dir}/manta-${state}.${ext}`, images?.[state]);
    }
  }
  for (const state of states) {
    const stopped = state === "stopped", animate = state === "running";
    save(`web/manta-${state}.svg`, svg(slots.web, 0, stopped, animate));
    const manta = ray(slots.web, 0, stopped, animate);
    for (const { key, title, symbol, name } of layouts) {
      const art = fit(0, symbol(manta) + "\n  " + name);
      save(`web/${key}-${state}.svg`, vector(816, 264, 136, title, art));
    }
  }
  for (const { key, title, en, wordmark, name } of layouts) {
    assert(!/<text\b|font-family/.test(wordmark), "Wordmarks must be outlines");
    save(`wordmarks/${key}.svg`, wordmark);
    // Crop only the mark slot from the horizontal logo. Preserve its optical spacing.
    const label = vector(336, 176, 84, title, fit(en ? -52 : 0, name));
    save(`desktop/name/${key}.svg`, label);
    save(`desktop/name/${key}@2x.png`, write
      ? await sharp(Buffer.from(label)).resize(168, 88).png().toBuffer() : undefined);
  }
  const file = "brand/proofs/status.gif";
  output(file, write ? await proof(sharp, layouts, palette) : read(file));
}
