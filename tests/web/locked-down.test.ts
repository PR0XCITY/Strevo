import { readdirSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

interface Capability {
  identifier: string;
  windows: string[];
  platforms?: string[];
  permissions: string[];
  remote?: unknown;
}

const FOLDER = "src-tauri/capabilities";
const OWN = /^allow-/;

function readCapabilities() {
  const l: Capability[] = [];
  for (const n of readdirSync(FOLDER)) l.push(JSON.parse(readFileSync(`${FOLDER}/${n}`, "utf8")) as Capability);
  return l;
}

function findAll(file: string, r: RegExp) {
  const l = new Set<string>();
  for (const m of readFileSync(file, "utf8").matchAll(r)) if (m[1]) l.add(m[1]);
  return [...l].sort();
}

const config = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")) as {
  app: { security: { csp: string }; withGlobalTauri?: boolean };
  plugins: { updater: Record<string, unknown> & { endpoints: string[] } };
};

test("the page may load only its own files", function run() {
  const csp = config.app.security.csp;
  expect(csp.startsWith("default-src 'none'")).toBe(true);
  expect(csp).not.toMatch(/unsafe|https:|\*|data:|blob:/);
  expect(config.app.withGlobalTauri).toBeUndefined();
});

test("every command is known, allowed somewhere and used by the page", function run() {
  const known = findAll("src-tauri/build.rs", /^ {4}"([a-z_]+)",$/gm);
  const allowed = new Set<string>();
  for (const c of readCapabilities())
    for (const p of c.permissions) if (OWN.test(p)) allowed.add(p.slice(6).replaceAll("-", "_"));
  expect([...allowed].sort()).toEqual(known);
  expect(findAll("src-tauri/src/lib.rs", /^ {12}(?:\w+::)+(\w+),$/gm)).toEqual(known);
  const used = [...findAll("src/api.ts", /invoke<[^(]*>\("(\w+)"/g)];
  expect(used).toEqual(known);
});

test("no window gets remote pages, plugins or whole default sets", function run() {
  for (const c of readCapabilities()) {
    expect(c.remote).toBeUndefined();
    expect(c.windows).not.toContain("*");
    for (const p of c.permissions) {
      expect(p).toMatch(/^allow-|^core:(event|window|app):allow-/);
      expect(p).not.toMatch(/default|core:event:allow-emit/);
    }
  }
});

test("the tray panel can only read itself and open the app", function run() {
  const l: string[] = [];
  for (const c of readCapabilities()) if (c.windows.includes("panel")) l.push(...c.permissions);
  expect(l.sort()).toEqual(["allow-load-panel", "allow-open-main", "allow-popup-ready"]);
});

test("updates come from one address and need a signed version", function run() {
  const u = config.plugins.updater;
  expect(u.endpoints).toEqual(["https://github.com/PR0XCITY/Strevo/releases/latest/download/latest.json"]);
  expect(u.requireSignedVersion).toBe(true);
  expect(Object.keys(u).sort()).toEqual(["endpoints", "pubkey", "requireSignedVersion", "windows"]);
});

test("Android keeps its data and its parts to itself", function run() {
  const m = readFileSync("src-tauri/gen/android/app/src/main/AndroidManifest.xml", "utf8");
  expect(m).toContain('android:allowBackup="false"');
  expect(m.match(/exported="true"/g)).toHaveLength(1);
  expect(m).not.toContain("<provider");
  const l: string[] = [];
  for (const x of m.matchAll(/uses-permission android:name="android\.permission\.(\w+)"/g)) l.push(x[1] ?? "");
  expect(l.sort()).toEqual(["ACCESS_LOCAL_NETWORK", "CAMERA", "INTERNET", "POST_NOTIFICATIONS", "RECEIVE_BOOT_COMPLETED"]);
  const g = readFileSync("src-tauri/gen/android/app/build.gradle.kts", "utf8");
  expect(g).toMatch(/defaultConfig \{\s+manifestPlaceholders\["usesCleartextTraffic"\] = "false"/);
});

test("the source never turns text into markup or code", function run() {
  function readTree(d: string): string[] {
    const l: string[] = [];
    for (const e of readdirSync(d, { withFileTypes: true })) {
      if (e.isDirectory()) l.push(...readTree(`${d}/${e.name}`));
      else if (/\.tsx?$/.test(e.name)) l.push(readFileSync(`${d}/${e.name}`, "utf8"));
    }
    return l;
  }
  for (const s of readTree("src")) expect(s).not.toMatch(/dangerouslySetInnerHTML|innerHTML|eval\(|new Function/);
});
