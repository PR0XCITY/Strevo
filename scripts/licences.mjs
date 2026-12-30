import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const OUT = "src/licences.json";
const TARGETS = ["x86_64-pc-windows-msvc", "aarch64-linux-android"];
const NPM = ["react", "react-dom", "scheduler", "@tauri-apps/api", "@fontsource-variable/quicksand"];
const ANDROID = [
  "AndroidX activity",
  "AndroidX appcompat",
  "AndroidX core",
  "AndroidX lifecycle",
  "AndroidX webkit",
  "Jackson",
  "Kotlin standard library",
  "Material Components for Android",
];
const SAME_TEXT = { "alloc-stdlib": "alloc-no-stdlib", selectors: "cssparser" };
const TEXT_NAME = /^(licen[cs]e|copying|unlicense|notice)/i;
const CHOICES = [/mit/i, /unlicense/i, /apache/i, /^licen[cs]e(\.|$)/i, /./];

function readCrates() {
  const found = new Map();
  for (const t of TARGETS) {
    const args = ["metadata", "--format-version", "1", "--locked", "--filter-platform", t];
    const m = JSON.parse(execFileSync("cargo", args, { maxBuffer: 2 ** 28 }).toString());
    const nodes = new Map();
    for (const n of m.resolve.nodes) nodes.set(n.id, n);
    const packages = new Map();
    for (const p of m.packages) packages.set(p.id, p);
    const open = [...m.workspace_members];
    const seen = new Set(open);
    while (open.length > 0) {
      const id = open.pop();
      const p = packages.get(id);
      if (p.source) found.set(`${p.name} ${p.version}`, p);
      for (const d of nodes.get(id).deps) {
        if (!seen.has(d.pkg) && isShipped(d)) {
          seen.add(d.pkg);
          open.push(d.pkg);
        }
      }
    }
  }
  return found;
}

function isShipped(d) {
  for (const k of d.dep_kinds) if (k.kind === null) return true;
  return false;
}

function clean(s) {
  return s.replace(/\r/g, "").replace(/[ \t]+$/gm, "").replace(/\n{3,}/g, "\n\n").trim();
}

function findText(folder) {
  const names = [];
  for (const n of readdirSync(folder).sort()) if (TEXT_NAME.test(n)) names.push(n);
  for (const c of CHOICES) {
    for (const n of names) {
      const p = join(folder, n);
      if (!c.test(n)) continue;
      try {
        return clean(readFileSync(p, "utf8"));
      } catch {
        continue;
      }
    }
  }
  return "";
}

function plainText(licence, authors) {
  const who = authors.length > 0 ? authors.join(", ") : "the authors";
  if (/MIT/.test(licence)) return `Copyright (c) ${who.replace(/ <[^>]*>/g, "")}\n\n${MIT}`;
  return "";
}

const found = readCrates();
const MIT = findText(dirname(found.get([...found.keys()].find(isSerde)).manifest_path)).replace(/^[\s\S]*?(?=Permission is)/, "");
const APACHE = readApache();

function isSerde(k) {
  return k.startsWith("serde ");
}

function readApache() {
  for (const p of found.values()) {
    const f = join(dirname(p.manifest_path), "LICENSE-APACHE");
    if (existsSync(f)) {
      const t = clean(readFileSync(f, "utf8"));
      if (t.includes("END OF TERMS")) return t;
    }
  }
  throw new Error("no Apache text");
}

function borrowText(name) {
  const from = SAME_TEXT[name];
  for (const p of found.values()) if (p.name === from) return findText(dirname(p.manifest_path));
  return "";
}

const rows = [];
for (const [name, p] of found) {
  const licence = p.license ?? "See text";
  const text = findText(dirname(p.manifest_path)) || borrowText(p.name) || plainText(licence, p.authors) || (/Apache/.test(licence) ? APACHE : "");
  rows.push({ name, licence, text });
}
for (const n of NPM) {
  const d = join("node_modules", n);
  const p = JSON.parse(readFileSync(join(d, "package.json"), "utf8"));
  rows.push({ name: `${n} ${p.version}`, licence: p.license, text: findText(d) });
}
for (const n of ANDROID) rows.push({ name: n, licence: "Apache-2.0", text: APACHE });
rows.push({ name: "SQLite", licence: "Public domain", text: "The author disclaims copyright to this source code." });

const missing = [];
const texts = new Map();
const list = [];
for (const r of rows.sort(byName)) {
  if (!r.text) missing.push(`${r.name} ${r.licence}`);
  if (!texts.has(r.text)) texts.set(r.text, texts.size);
  list.push([r.name, r.licence, texts.get(r.text)]);
}
if (missing.length > 0) {
  console.error(`No licence text for:\n${missing.join("\n")}`);
  process.exit(1);
}

function byName(a, b) {
  const [x, y] = [a.name.toLowerCase(), b.name.toLowerCase()];
  return x < y ? -1 : x > y ? 1 : 0;
}

const out = `${JSON.stringify({ list, texts: [...texts.keys()] }, null, 1)}\n`;
if (process.argv.includes("--check")) {
  if (!existsSync(OUT) || readFileSync(OUT, "utf8") !== out) {
    console.error("The licences page is out of date. Run npm run licences.");
    process.exit(1);
  }
} else {
  writeFileSync(OUT, out);
  console.log(`${list.length} parts, ${texts.size} texts`);
}
