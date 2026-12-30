export function greet(hour: number, name: string): string {
  const w = hour >= 3 && hour < 12 ? "morning" : hour >= 12 && hour < 17 ? "afternoon" : "evening";
  return name ? `Good ${w}, ${name}` : `Good ${w}`;
}
