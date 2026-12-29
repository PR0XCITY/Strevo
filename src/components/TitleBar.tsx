import type { MouseEvent, ReactNode } from "react";
import { dragWindow, isDesktop, toggleMaximized } from "../window";
import styles from "./TitleBar.module.css";
import { WindowButtons } from "./WindowButtons";

function moveWindow(e: MouseEvent) {
  if (!isDesktop || e.button !== 0) return;
  if (e.target instanceof Element && e.target.closest("button, a, input")) return;
  void (e.detail === 2 ? toggleMaximized() : dragWindow());
}

interface Props {
  className?: string;
  children?: ReactNode;
}

export function TitleBar({ className = "", children }: Props) {
  return (
    <header className={`${styles.bar} ${className}`} onMouseDown={moveWindow}>
      {children}
      <WindowButtons />
    </header>
  );
}
