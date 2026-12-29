import { useEffect, useState } from "react";

const SECOND = 1000;

export function useNow(ends: number) {
  const [now, setNow] = useState(Date.now);
  useEffect(
    function tick() {
      if (now >= ends) return;
      function read() {
        setNow(Date.now());
      }
      const t = setTimeout(read, (ends - now) % SECOND || SECOND);
      document.addEventListener("visibilitychange", read);
      return function stop() {
        clearTimeout(t);
        document.removeEventListener("visibilitychange", read);
      };
    },
    [now, ends],
  );
  return now;
}

export function secondsLeft(ends: number, now: number) {
  return Math.max(0, Math.ceil((ends - now) / SECOND));
}

export function clockText(s: number) {
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}
