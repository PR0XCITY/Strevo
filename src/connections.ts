import { useCallback, useEffect, useState } from "react";
import { readConnections, type ConnectionsView } from "./api";
import { errorText, useDesk } from "./desk";
import { follow } from "./window";

function ignore() {
  return null;
}

export function useConnections() {
  const { say } = useDesk();
  const [connections, setConnections] = useState<ConnectionsView | null>(null);

  const reread = useCallback(function reread() {
    readConnections().then(setConnections, ignore);
  }, []);

  useEffect(
    function followConnections() {
      reread();
      return follow("synced", reread);
    },
    [reread],
  );

  async function change(p: Promise<ConnectionsView>) {
    try {
      setConnections(await p);
      return true;
    } catch (e) {
      say(errorText(e));
      return false;
    }
  }

  return { connections, change };
}
