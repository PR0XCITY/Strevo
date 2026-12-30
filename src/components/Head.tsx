import type { ReactNode } from "react";
import styles from "./Head.module.css";

interface Props {
  title: string;
  line?: ReactNode;
  children?: ReactNode;
}

export function Head({ title, line, children }: Props) {
  return (
    <div className={styles.head}>
      <div className={styles.text}>
        <h1>{title}</h1>
        {line && <div className={styles.line}>{line}</div>}
      </div>
      <div className={styles.action}>{children}</div>
    </div>
  );
}
