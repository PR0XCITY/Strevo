import { cpSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const LINE = /^([0-9a-f]{64}) {2}(Strevo-(\d+\.\d+\.\d+)-(windows-x64\.exe|android\.apk))$/;

const [sums, out] = process.argv.slice(2);
const words = {};
for (const s of readFileSync(sums, "utf8").trim().split(/\r?\n/)) {
  const m = LINE.exec(s);
  if (!m) throw new Error("The sums file does not look right");
  const side = m[4].startsWith("windows") ? "WINDOWS" : "ANDROID";
  words[`${side}_SUM`] = m[1];
  words[`${side}_FILE`] = m[2];
  words.VERSION = m[3];
}

function fill(all, name) {
  if (!words[name]) throw new Error(`Nothing for ${name}`);
  return words[name];
}

cpSync("site", out, { recursive: true });
for (const n of readdirSync(out)) {
  if (!n.endsWith(".html")) continue;
  const p = join(out, n);
  writeFileSync(p, readFileSync(p, "utf8").replace(/\{\{(\w+)\}\}/g, fill));
}
