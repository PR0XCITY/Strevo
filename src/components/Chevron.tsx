import styles from "./Chevron.module.css";

const PATHS = { left: "M8 2 L2 8 L8 14", right: "M2 2 L8 8 L2 14" };

interface Props {
  side: "left" | "right";
  label: string;
  onClick: () => void;
}

export function Chevron({ side, label, onClick }: Props) {
  return (
    <button className={styles.chevron} aria-label={label} onClick={onClick}>
      <svg width="10" height="16" viewBox="0 0 10 16" aria-hidden="true">
        <path
          d={PATHS[side]}
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
    </button>
  );
}
