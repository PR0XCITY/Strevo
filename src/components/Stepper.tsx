import { Icon } from "./Icon";
import styles from "./Stepper.module.css";

interface Props {
  what: string;
  unit: string;
  value: number;
  least: number;
  most: number;
  step: number;
  onChange: (n: number) => void;
}

export function Stepper({ what, unit, value, least, most, step, onChange }: Props) {
  function less() {
    onChange(Math.max(least, value - step));
  }

  function more() {
    onChange(Math.min(most, value + step));
  }

  return (
    <div className={styles.stepper} role="group" aria-label={what}>
      <button
        type="button"
        aria-label={`${step} ${what} less`}
        disabled={value <= least}
        onClick={less}
      >
        <Icon name="less" />
      </button>
      <b aria-live="polite">
        {value} {unit}
      </b>
      <button
        type="button"
        aria-label={`${step} ${what} more`}
        disabled={value >= most}
        onClick={more}
      >
        <Icon name="more" />
      </button>
    </div>
  );
}
