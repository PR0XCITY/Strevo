import {
  useEffect,
  useRef,
  type CSSProperties,
  type KeyboardEvent,
  type MouseEvent,
  type ToggleEvent,
} from "react";
import styles from "./Menu.module.css";

export interface MenuItem {
  name: string;
  onPick: () => void;
}

export interface MenuSpot {
  x: number;
  y: number;
}

export function spotOf(e: MouseEvent<HTMLElement>): MenuSpot {
  if (e.type === "contextmenu") return { x: e.clientX, y: e.clientY };
  const r = e.currentTarget.getBoundingClientRect();
  return { x: r.left, y: r.bottom };
}

interface Props {
  label: string;
  spot: MenuSpot;
  items: MenuItem[];
  onClose: () => void;
}

export function Menu({ label, spot, items, onClose }: Props) {
  const r = useRef<HTMLDivElement>(null);

  useEffect(function openMenu() {
    r.current?.showPopover();
    r.current?.querySelector("button")?.focus();
  }, []);

  function watch(e: ToggleEvent) {
    if (e.newState === "closed") onClose();
  }

  function move(e: KeyboardEvent) {
    const l = [...(r.current?.querySelectorAll("button") ?? [])];
    const k = l.indexOf(document.activeElement as HTMLButtonElement);
    const n = { ArrowDown: k + 1, ArrowUp: k - 1, Home: 0, End: l.length - 1 }[e.key];
    if (n === undefined) return;
    e.preventDefault();
    l.at(n % l.length)?.focus();
  }

  function renderItem(i: MenuItem) {
    function pick() {
      onClose();
      i.onPick();
    }
    return (
      <button key={i.name} type="button" role="menuitem" className={styles.item} onClick={pick}>
        {i.name}
      </button>
    );
  }

  const s = { "--x": `${spot.x}px`, "--y": `${spot.y}px`, "--rows": items.length };
  return (
    <div
      ref={r}
      popover="auto"
      role="menu"
      aria-label={label}
      className={styles.menu}
      style={s as CSSProperties}
      onToggle={watch}
      onKeyDown={move}
    >
      {items.map(renderItem)}
    </div>
  );
}

interface DotsProps {
  name: string;
  className?: string;
  onOpen: (s: MenuSpot) => void;
}

export function Dots({ name, className = "", onOpen }: DotsProps) {
  function open(e: MouseEvent<HTMLElement>) {
    onOpen(spotOf(e));
  }
  return (
    <button
      type="button"
      className={`${styles.dots} ${className}`}
      aria-label={`More for ${name}`}
      aria-haspopup="menu"
      title="More"
      onClick={open}
    >
      <svg width="4" height="16" viewBox="0 0 4 16" aria-hidden="true">
        <path
          d="M2 2 V2 M2 8 V8 M2 14 V14"
          stroke="currentColor"
          strokeWidth="2.6"
          strokeLinecap="round"
        />
      </svg>
    </button>
  );
}
