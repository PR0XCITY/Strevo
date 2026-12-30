import { useEffect, useState } from "react";
import { answerPairing, cancelPairing, offerPairing, type LinkView } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { useLink } from "../link";
import styles from "./PairSheet.module.css";

const EDGE = 4;
const SECOND = 1000;

function drawCells(size: number, cells: boolean[]) {
  let d = "";
  for (let k = 0; k < cells.length; k++) {
    if (cells[k]) d += `M${(k % size) + EDGE} ${Math.floor(k / size) + EDGE}h1v1h-1z`;
  }
  return d;
}

function Code({ offer: o }: { offer: NonNullable<LinkView["offer"]> }) {
  const w = o.size + EDGE * 2;
  return (
    <svg
      className={styles.code}
      viewBox={`0 0 ${w} ${w}`}
      role="img"
      aria-label="Pairing code for your phone"
      shapeRendering="crispEdges"
    >
      <path d={drawCells(o.size, o.cells)} />
    </svg>
  );
}

export function HostPair() {
  const { close, say } = useDesk();
  const { link, setLink, reread } = useLink();
  const [known, setKnown] = useState<number | null>(null);
  const [error, setError] = useState("");
  const [hasOffer, setHasOffer] = useState(false);

  useEffect(
    function start() {
      function show(l: LinkView) {
        setLink(l);
        setKnown(l.devices.length);
        setHasOffer(true);
      }
      function fail(e: unknown) {
        setError(errorText(e));
      }
      offerPairing().then(show, fail);
      return function stop() {
        void cancelPairing();
      };
    },
    [setLink],
  );

  const seconds = link?.offer?.seconds;
  useEffect(
    function watchTheClock() {
      if (!seconds) return;
      const t = setTimeout(reread, seconds * SECOND + SECOND / 2);
      return function stop() {
        clearTimeout(t);
      };
    },
    [seconds, reread],
  );

  const guest = link?.guest;
  const isPaired = known !== null && (link?.devices.length ?? 0) > known;

  async function renew() {
    try {
      setLink(await offerPairing());
      setError("");
    } catch (e) {
      setError(errorText(e));
    }
  }

  async function answer(yes: boolean) {
    setLink(await answerPairing(yes));
    if (!yes) {
      say("Not paired.");
      close();
    }
  }

  function accept() {
    void answer(true);
  }

  function refuse() {
    void answer(false);
  }

  const title = isPaired ? "Your phone is paired" : guest ? "Same number on your phone?" : "Add your phone";
  return (
    <Sheet title={title} closeLabel={isPaired ? "Done" : "Cancel"} onClose={close}>
      {isPaired ? (
        <p className={styles.text}>
          Everything you pour on one shows on the other when both are on the same network.
        </p>
      ) : guest ? (
        <>
          <p className={styles.text}>{guest.name} wants to join. Its screen must show this number.</p>
          <div className={styles.digits}>{guest.code}</div>
          <div className={styles.buttons}>
            <Button kind="main" data-first onClick={accept}>
              It is the same
            </Button>
            <Button kind="plain" onClick={refuse}>
              It is not
            </Button>
          </div>
        </>
      ) : link?.offer ? (
        <>
          <p className={styles.text}>
            Open Strevo on your phone, More, Settings, Connect. Then point its camera here. The code
            works for 2 minutes.
          </p>
          <Code offer={link.offer} />
          <p className={styles.quiet}>
            Both need the same network. Your phone&apos;s hotspot works too. If Windows asks whether
            Strevo may use the network, say yes.
          </p>
        </>
      ) : (
        hasOffer && (
          <>
            <p className={styles.text}>{link?.problem ?? "That code has run out."}</p>
            <div className={styles.buttons}>
              <Button onClick={renew}>Show a new code</Button>
            </div>
          </>
        )
      )}
      {error && <p className={styles.error}>{error}</p>}
    </Sheet>
  );
}
