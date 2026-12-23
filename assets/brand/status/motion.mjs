// Project the approved drawing into a continuous 3.4 second swim cycle.
// No fonts, graphics tools or native dependencies are needed to check these vectors.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const logo = readFileSync(new URL("../manta.svg", import.meta.url), "utf8");
const palette = [...logo.matchAll(/fill="(#[a-f0-9]{6})"/gi)].map((m) => m[1]);
const centres = [...logo.matchAll(/<ellipse cx="([\d.]+)" cy="([\d.]+)"/g)].map((m) => [
  Number(m[1]),
  Number(m[2]),
]);
assert.equal(centres.length, 2);
assert.equal(palette.length, 3);
const paths = ["body", "fold"].map((id) =>
  logo
    .match(new RegExp('id="' + id + '"[^>]+ d="([^"]+)"'))[1]
    .match(/[MCZ]|-?\d+(?:\.\d+)?/g)
    .map((t) => (isNaN(t) ? t : Number(t))),
);

const slate = ["#909090", "#BFBFBF", "#353535"];
export const slots = {
  expanded: { w: 104, h: 88, span: 94, eye: 26, ry: 40 },
  compact: { w: 88, h: 88, span: 85, eye: 28, ry: 43 },
  small: { w: 64, h: 64, span: 62, eye: 31, ry: 46 },
  web: { w: 520, h: 440, span: 470, eye: 15.5, ry: 29.5 },
};
export const duration = 3400;
const TAU = Math.PI * 2,
  { sin, cos, abs } = Math;
const round = (n) => Math.round(n * 100) / 100;

// The central body keeps a rigid eye line. Sweep each wing from shoulder
// to tip with delayed dihedral and a smaller backward sweep in depth.
function pose(t, slot) {
  const phase = t * TAU,
    roll = 0.018 * sin(phase),
    displacement = -23 * sin(phase) + 5 * sin(2 * phase);
  const dx = 5 * sin(phase),
    cache = new Map();
  function project(x, y) {
    const key = x + "," + y;
    if (cache.has(key)) return cache.get(key);
    const lateral = x - 626.5,
      side = lateral < 0 ? -1 : 1;
    const joint = 126,
      wing = 407,
      reach = Math.max(0, abs(lateral) - joint);
    let X = lateral,
      Y = y - 564.5,
      Z = 0;
    if (reach > 0) {
      const section = reach / 28;
      // Forward kinematics preserve the length of each short wing segment.
      for (let i = 0; i < 28; i++) {
        const u = ((i + 0.5) * section) / wing;
        const lag = 1.44 * u - 0.51 + 0.07 * side;
        const amplitude = (0.225 + 0.325 * u) * (1 - Math.exp(-9 * u));
        const a = amplitude * (sin(phase - lag) + sin(lag));
        const b = 0.22 * u * (cos(phase - lag) - cos(lag));
        X += side * section * (cos(a) * cos(b) - 1);
        Y += section * sin(a);
        Z += section * cos(a) * sin(b);
      }
      const taper = Math.min(1, reach / wing);
      Y += (564.5 - y) * 0.045 * sin(phase) * taper;
    }
    const k = 2300 / (2300 - Z);
    const point = [
      626.5 + dx + (X * cos(roll) - Y * sin(roll)) * k,
      564.5 + displacement + (Y * cos(roll) + X * sin(roll)) * k,
    ];
    cache.set(key, point);
    return point;
  }
  // Map each contour point together with its tangent.
  // Split long cubics so the turning tips and the trailing edge stay smooth.
  function handle(p, c) {
    const anchor = project(...p),
      tangent = project(...p.map((v, i) => v + (c[i] - v) * 0.001));
    return anchor.map((v, i) => round(v + (tangent[i] - v) * 1000)).join(" ");
  }
  const pair = (point) =>
    project(...point)
      .map(round)
      .join(" ");
  function cubic(a, b, c, d) {
    return "C" + handle(a, b) + " " + handle(d, c) + " " + pair(d);
  }
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const curves = paths.map((commands) => {
    let p = commands.slice(1, 3),
      result = "M" + pair(p);
    for (let j = 3; commands[j] === "C"; j += 7) {
      const a = p,
        b = commands.slice(j + 1, j + 3),
        c = commands.slice(j + 3, j + 5),
        d = commands.slice(j + 5, j + 7);
      if (abs(d[0] - a[0]) > 150) {
        const ab = mid(a, b),
          bc = mid(b, c),
          cd = mid(c, d);
        const m = mid(ab, bc),
          n = mid(bc, cd),
          k = mid(m, n);
        result += cubic(a, ab, m, k) + cubic(k, n, cd, d);
      } else result += cubic(a, b, c, d);
      p = d;
    }
    return result + "Z";
  });
  // A quick soft blink in the recovery stroke.
  const blink = abs(t - 0.7) / 0.036,
    open = blink >= 1 ? 1 : 1 - (0.84 * (1 + cos(blink * Math.PI))) / 2;
  const eyes = centres.map(([x, y]) => {
    const [cx, cy] = project(x, y).map(round);
    return { cx, cy, rx: slot.eye, ry: round(slot.ry * open) };
  });
  return { curves, eyes };
}
export function ray(slot, t = 0, gray = false, animate = false) {
  const colors = gray ? slate : palette;
  const p = pose(t, slot),
    keyframes = animate ? Array.from({ length: 41 }, (_, i) => pose(i / 40, slot)) : [];
  const motion = (attr, fn) =>
    animate
      ? `<animate attributeName="${attr}" dur="${duration}ms" repeatCount="indefinite" values="${keyframes.map(fn).join(";")}"/>`
      : "";
  const body = p.curves
    .map((d, i) => `<path fill="${colors[i]}" d="${d}">${motion("d", (f) => f.curves[i])}</path>`)
    .join("\n");
  const face = p.eyes
    .map(
      (eye, i) =>
        `<ellipse fill="${colors[2]}" cx="${eye.cx}" cy="${eye.cy}" rx="${eye.rx}" ry="${eye.ry}">${["cx", "cy", "ry"].map((key) => motion(key, (f) => f.eyes[i][key])).join("")}</ellipse>`,
    )
    .join("\n");
  return `\n${body}\n${face}\n`;
}

export function svg(slot, t = 0, gray = false, animate = false) {
  const { w, h, span } = slot;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">
<title>Marsa · مرسى</title>
<g transform="translate(${w / 2} ${h / 2}) scale(${span / 1069}) translate(-626.5 -564.5)">${ray(slot, t, gray, animate)}</g>
</svg>\n`;
}

for (const slot of Object.values(slots)) assert.deepEqual(pose(0, slot), pose(1, slot));
