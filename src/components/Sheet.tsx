import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent,
  type ReactNode,
} from "react";
import { Button } from "./Button";
import styles from "./Sheet.module.css";
import { WindowButtons } from "./WindowButtons";

function readFocus() {
  return document.activeElement;
}

interface Props {
  title: string;
  closeLabel?: string;
  width?: number;
  isTall?: boolean;
  onClose: () => void;
  children: ReactNode;
}

export function Sheet({ title, closeLabel = "Close", width = 460, isTall = false, onClose, children }: Props) {
  const r = useRef<HTMLDialogElement>(null);

  const [opener] = useState(readFocus);

  useEffect(
    function openSheet() {
      const d = r.current;
      if (d && !d.open) {
        d.showModal();
        (d.querySelector<HTMLElement>("[data-first]") ?? d).focus();
      }
      return function goBack() {
        if (opener instanceof HTMLElement) opener.focus();
      };
    },
    [opener],
  );

  function closeOutside(e: MouseEvent) {
    if (e.target === r.current) onClose();
  }

  return (
    <dialog
      ref={r}
      tabIndex={-1}
      className={styles.layer}
      style={{ "--sheet-width": `${width}px` } as CSSProperties}
      aria-label={title}
      onClose={onClose}
      onMouseDown={closeOutside}
    >
      <div className={`${styles.sheet} ${isTall ? styles.tall : ""}`}>
        <div className={styles.top}>
          <h2>{title}</h2>
          <Button kind="plain" onClick={onClose}>
            {closeLabel}
          </Button>
        </div>
        <div className={styles.body}>{children}</div>
      </div>
      <WindowButtons />
    </dialog>
  );
}
