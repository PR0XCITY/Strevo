import { useEffect, useState } from "react";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

type Part = [name: string, licence: string, text: number];

interface Licences {
  list: Part[];
  texts: string[];
}

async function readLicences() {
  return (await import("../licences.json")).default as unknown as Licences;
}

export function LicencesSheet() {
  const { open } = useDesk();
  const [licences, setLicences] = useState<Licences | null>(null);
  const [part, setPart] = useState<Part | null>(null);

  useEffect(function read() {
    void readLicences().then(setLicences);
  }, []);

  function goBack() {
    open("settings");
  }

  function showList() {
    setPart(null);
  }

  function renderPart(p: Part) {
    function show() {
      setPart(p);
    }
    return (
      <button key={p[0]} className={styles.part} onClick={show}>
        <span>{p[0]}</span>
        <span>{p[1]}</span>
      </button>
    );
  }

  if (part) {
    return (
      <Sheet key="text" title={part[0]} width={500} isTall onClose={goBack}>
        <div>
          <Button kind="plain" data-first onClick={showList}>
            All licences
          </Button>
        </div>
        <p className={`${styles.muted} ${styles.wrapped}`}>{licences?.texts[part[2]]}</p>
      </Sheet>
    );
  }

  return (
    <Sheet key="list" title="Licences" closeLabel="Back" width={500} isTall onClose={goBack}>
      <p className={styles.muted}>Strevo is built with the work of these people. Thank you.</p>
      <div>{licences?.list.map(renderPart)}</div>
    </Sheet>
  );
}
