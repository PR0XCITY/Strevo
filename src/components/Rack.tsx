import type { CSSProperties, ReactNode } from "react";
import styles from "./Rack.module.css";

interface Props {
  height: number;
  label?: string;
  className?: string;
  children: ReactNode;
}

export function Rack({ height, label, className = "", children }: Props) {
  return (
    <div
      className={`${styles.rack} ${className}`}
      style={{ "--rack": height } as CSSProperties}
      role={label ? "group" : undefined}
      aria-label={label}
    >
      {children}
    </div>
  );
}

interface StandProps {
  isLit?: boolean;
  children: ReactNode;
}

export function Stand({ isLit = false, children }: StandProps) {
  return (
    <span className={`${styles.stand} ${isLit ? styles.lit : ""}`}>
      <span className={styles.glass}>{children}</span>
    </span>
  );
}

export function RackLabel({ children }: { children: ReactNode }) {
  return <span className={styles.label}>{children}</span>;
}
