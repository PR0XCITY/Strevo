import { clockText, secondsLeft, useNow } from "../countdown";

export function Countdown({ ends }: { ends: number }) {
  const s = secondsLeft(ends, useNow(ends));
  return <>{s > 0 ? `${clockText(s)} left` : "Time's up"}</>;
}
