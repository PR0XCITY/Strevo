export function readNumber(s: string): number | null {
  const t = s.trim().replace(",", ".");
  return /^\d+(\.\d+)?$/.test(t) ? Number(t) : null;
}

export function writeNumber(n: number | null): string {
  return n === null ? "" : String(n);
}
