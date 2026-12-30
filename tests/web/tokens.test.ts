import { readFileSync } from "node:fs";
import { expect, test } from "vitest";

const css = readFileSync("src/tokens.css", "utf8");

function readBlock(start: string) {
  const i = css.indexOf(start);
  if (i < 0) throw new Error(`no ${start}`);
  const r: Record<string, string> = {};
  for (const m of css.slice(i, css.indexOf("}", i)).matchAll(/--([\w-]+):\s*([^;]+);/g)) {
    r[m[1] ?? ""] = m[2] ?? "";
  }
  return r;
}

function parseHex(s: string) {
  return [1, 3, 5].map(function part(i) {
    return parseInt(s.slice(i, i + 2), 16);
  });
}

function lay(tint: string, base: string) {
  const n = (tint.match(/[\d.]+/g) ?? []).map(Number);
  const a = n[3] ?? 1;
  return parseHex(base).map(function mix(b, i) {
    return (n[i] ?? 0) * a + b * (1 - a);
  });
}

function light(c: number[]) {
  const [r = 0, g = 0, b = 0] = c.map(function line(v) {
    const x = v / 255;
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: number[], b: number[]) {
  const [x, y] = [light(a), light(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const base = readBlock(":root {");
const accents = { amber: "#e6b06a", sage: "#b3c79a", blue: "#8cc9de", rose: "#e39a86" };

test.each(Object.entries(accents))("text can be read in %s", function run(name, accent) {
  const t: Record<string, string> = { ...base, ...readBlock(`[data-colour='${name}']`) };
  function pick(k: string) {
    return t[k] ?? "";
  }
  expect(pick("accent")).toBe(accent);
  for (const g of ["bg", "sheet", "tag"]) {
    for (const k of ["text", "text-2", "text-list", "text-3", "accent", "mark"]) {
      const n = contrast(parseHex(pick(k)), parseHex(pick(g)));
      expect(n, `${k} on ${g}`).toBeGreaterThanOrEqual(4.5);
    }
    const n = contrast(parseHex(pick("accent")), lay(pick("tint"), pick(g)));
    expect(n, `accent on tint over ${g}`).toBeGreaterThanOrEqual(4.5);
  }
  for (const k of ["accent", "accent-light"]) {
    const n = contrast(parseHex(pick("on-accent")), parseHex(pick(k)));
    expect(n, `on-accent on ${k}`).toBeGreaterThanOrEqual(4.5);
  }
});
