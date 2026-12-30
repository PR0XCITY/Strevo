import { Icon, type IconName } from "./Icon";
import styles from "./IconButton.module.css";

interface Props {
  icon: IconName;
  label: string;
  isTinted?: boolean;
  onClick: () => void;
}

export function IconButton({ icon, label, isTinted = false, onClick }: Props) {
  return (
    <button
      type="button"
      className={`${styles.button} ${isTinted ? styles.tinted : ""}`}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <Icon name={icon} />
    </button>
  );
}
