import { useEffect, useRef, type RefObject } from "react";
import { popupReady } from "../api";

export function usePopup(isReady: boolean): RefObject<HTMLElement | null> {
  const r = useRef<HTMLElement>(null);
  useEffect(
    function report() {
      const e = r.current;
      if (!isReady || !e) return;
      function fit() {
        if (e) void popupReady(Math.ceil(e.getBoundingClientRect().height));
      }
      void document.fonts.ready.then(fit);
    },
    [isReady],
  );
  return r;
}
