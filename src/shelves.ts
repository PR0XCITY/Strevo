const ONE_SHELF = 6;
const ON_SMALL_SHELF = 6;

export function splitShelves<T>(l: T[]): T[][] {
  if (!l.length) return [];
  const n = l.length <= ONE_SHELF ? 1 : Math.ceil(l.length / ON_SMALL_SHELF);
  const size = Math.ceil(l.length / n);
  const r: T[][] = [];
  for (let i = 0; i < n; i++) r.push(l.slice(i * size, (i + 1) * size));
  return r;
}
