import { onBackButtonPress } from "@tauri-apps/api/app";
import { useEffect, useRef } from "react";
import { leaveApp } from "../api";

function closeTop() {
  const m = document.querySelector<HTMLElement>("[role=menu]:popover-open");
  if (m) {
    m.hidePopover();
    return true;
  }
  const d = [...document.querySelectorAll<HTMLDialogElement>("dialog[open]")].at(-1);
  if (!d) return false;
  const e = new Event("cancel", { cancelable: true });
  if (d.dispatchEvent(e)) d.close();
  else void leaveApp();
  return true;
}

export function useBack(tab: string, goTo: (id: string) => void) {
  const latest = useRef({ tab, goTo });

  useEffect(function keep() {
    latest.current = { tab, goTo };
  });

  useEffect(function listen() {
    function back() {
      const { tab: t, goTo: go } = latest.current;
      if (closeTop()) return;
      if (t === "today") void leaveApp();
      else go(["food", "inbox", "missed", "parked", "semester"].includes(t) ? "more" : "today");
    }
    const l = onBackButtonPress(back);
    return function stop() {
      void l.then(function drop(x) {
        void x.unregister();
      });
    };
  }, []);
}
