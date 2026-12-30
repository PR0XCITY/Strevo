import styles from "./Plank.module.css";

export function Plank({ className = "" }: { className?: string }) {
  return <div className={`${styles.plank} ${className}`} />;
}
