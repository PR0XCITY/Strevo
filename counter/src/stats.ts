import { shiftWeek } from "./message";
import type { Total } from "./totals";

const LEAST = 5;
const LATER = [1, 4, 8];
const WEEKS = 12;
const PARTS: Record<string, string> = {
  deadlines: "Deadlines",
  focus: "Focus",
  sync: "Phone sync",
  pack: "Class pack",
};

const STYLE = `body{margin:0;padding:48px 24px;background:#000;color:#f1e9df;font:500 13px/1.6 Quicksand,system-ui,sans-serif}
main{max-width:640px;margin:auto}h1{font-size:20px;font-weight:500}h2{margin:32px 0 6px;font-size:14px;font-weight:500;color:#e6b06a}
table{width:100%;border-collapse:collapse}td,th{padding:6px 0;border-top:1px solid #2c241c;text-align:right;font-weight:500}
td:first-child,th:first-child{text-align:left}th,p{color:#a3968a}`;

function escape(s: string) {
  return s.replace(/[&<>"]/g, function encode(c) {
    return `&#${c.charCodeAt(0)};`;
  });
}

function show(n: number) {
  if (n === 0) return "0";
  return n < LEAST ? `under ${LEAST}` : `${n}`;
}

function drawTable(title: string, heads: string[], rows: string[][]) {
  function drawRow(r: string[]) {
    return `<tr><td>${r.map(escape).join("</td><td>")}</td></tr>`;
  }
  const h = `<tr><th>${heads.map(escape).join("</th><th>")}</th></tr>`;
  const b = rows.map(drawRow).join("");
  return `<h2>${escape(title)}</h2><table>${h}${b}</table>`;
}

function byCount(a: Total, b: Total) {
  return b.n - a.n;
}

export function showStats(l: Total[], week: string) {
  function count(w: string, kind: string, name: string) {
    for (const t of l) if (t.week === w && t.kind === kind && t.name === name) return t.n;
    return 0;
  }

  function mostSeen(installed: string) {
    let n = 0;
    for (const t of l) if (t.kind === "installed" && t.name === installed) n = Math.max(n, t.n);
    return n;
  }

  function list(kind: string) {
    const r: string[][] = [];
    let few = 0;
    for (const t of [...l].sort(byCount)) {
      if (t.week !== week || t.kind !== kind) continue;
      if (t.n < LEAST) few += t.n;
      else r.push([PARTS[t.name] ?? t.name, show(t.n)]);
    }
    if (few > 0) r.push(["Smaller groups together", show(few)]);
    return r;
  }

  const active: string[][] = [];
  const stay: string[][] = [];
  for (let k = 0; k < WEEKS; k += 1) {
    const w = shiftWeek(week, -k);
    active.push([w, show(count(w, "all", "")), show(mostSeen(w))]);
    const r = [w];
    for (const n of LATER) {
      const later = shiftWeek(w, n);
      r.push(later > week ? "" : show(count(later, "installed", w)));
    }
    stay.push(r);
  }
  return `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Strevo</title><style>${STYLE}</style><main>
<h1>${show(count(week, "all", ""))} active this week</h1>
<p>Only people who said yes. The week starts on Monday and is still filling.</p>
${drawTable("Weeks", ["Week", "Active", "New installs"], active)}
<p>There is no id, so new installs is the most people from that install week seen in any one week.</p>
${drawTable("Still here", ["Installed", "1 week later", "4 weeks later", "8 weeks later"], stay)}
${drawTable("Versions", ["Version", "People"], list("version"))}
${drawTable("Systems", ["System", "People"], list("system"))}
${drawTable("Features used", ["Feature", "People"], list("uses"))}
</main></html>`;
}
