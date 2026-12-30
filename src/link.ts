import { useCallback, useEffect, useState } from "react";
import { readLink, syncNow, type LinkView } from "./api";
import { follow, isDesktop } from "./window";

const SYNC_MS = 30000;

function ignore() {
  return null;
}

export function useLink() {
  const [link, setLink] = useState<LinkView | null>(null);

  const reread = useCallback(function reread() {
    readLink().then(setLink, ignore);
  }, []);

  useEffect(
    function followLink() {
      reread();
      const a = follow("linked", reread);
      const b = follow("synced", reread);
      return function stop() {
        a();
        b();
      };
    },
    [reread],
  );

  return { link, setLink, reread };
}

export function useSync(refresh: () => void) {
  useEffect(
    function followSync() {
      const stopSynced = follow("synced", refresh);
      if (isDesktop) return stopSynced;
      function ask() {
        if (!document.hidden) syncNow().catch(ignore);
      }
      ask();
      const t = setInterval(ask, SYNC_MS);
      document.addEventListener("visibilitychange", ask);
      return function stop() {
        stopSynced();
        clearInterval(t);
        document.removeEventListener("visibilitychange", ask);
      };
    },
    [refresh],
  );
}
