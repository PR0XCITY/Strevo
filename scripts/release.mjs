import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const version = JSON.parse(readFileSync("package.json", "utf8")).version;
const EXE = `Strevo-${version}-windows-x64.exe`;
const APK = `Strevo-${version}-android.apk`;
const PLACE = `https://github.com/PR0XCITY/Strevo/releases/download/v${version}`;

function stop(s) {
  console.error(s);
  process.exit(1);
}

function readNotes() {
  const s = readFileSync("CHANGELOG.md", "utf8").replaceAll("\r", "");
  for (const p of s.split(/^## /m)) {
    if (p.startsWith(`${version} `) || p.startsWith(`${version}\n`)) return p.slice(p.indexOf("\n")).trim();
  }
  return stop(`CHANGELOG.md has nothing about ${version}`);
}

function checkVersions() {
  const cargo = /^version = "([^"]+)"/m.exec(readFileSync("Cargo.toml", "utf8"))?.[1];
  if (cargo !== version) stop(`Cargo.toml says ${cargo}, package.json says ${version}`);
  if (process.env.TAG && process.env.TAG !== `v${version}`) stop(`The tag is ${process.env.TAG}, the app is ${version}`);
  readNotes();
}

function findOne(folder, end) {
  const l = [];
  for (const e of readdirSync(folder, { recursive: true })) if (e.endsWith(end)) l.push(join(folder, e));
  if (l.length !== 1) stop(`Expected one ${end} in ${folder}, found ${l.length}`);
  return l[0];
}

function collect(from, to) {
  checkVersions();
  mkdirSync(to, { recursive: true });
  copyFileSync(findOne(from, `_${version}_x64-setup.exe`), join(to, EXE));
  copyFileSync(findOne(from, "release.apk"), join(to, APK));
  const signature = readFileSync(findOne(from, `_${version}_x64-setup.exe.sig`), "utf8").trim();
  let sums = "";
  for (const n of [EXE, APK]) {
    sums += `${createHash("sha256").update(readFileSync(join(to, n))).digest("hex")}  ${n}\n`;
  }
  writeFileSync(join(to, "SHA256SUMS.txt"), sums);
  const platforms = { "windows-x86_64": { signature, url: `${PLACE}/${EXE}` } };
  writeFileSync(join(to, "latest.json"), `${JSON.stringify({ version, platforms }, null, 2)}\n`);
  writeFileSync("out-notes.md", `${readNotes()}\n\nSHA-256\n\`\`\`\n${sums}\`\`\`\n`);
  console.log(sums);
}

const [task, from, to] = process.argv.slice(2);
if (task === "check") checkVersions();
else if (task === "collect" && from && to) collect(from, to);
else stop("Use: release.mjs check, or release.mjs collect <from> <to>");
