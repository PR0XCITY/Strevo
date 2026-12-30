import { pickWish, type WishView } from "../api";
import { useDesk } from "../desk";
import styles from "./WishPick.module.css";

export function WishPick({ wish: w, isShort = false }: { wish: WishView; isShort?: boolean }) {
  const { view, act } = useDesk();
  function pick() {
    void act(pickWish(view.day.date, w.id));
  }
  return (
    <button
      type="button"
      className={`${styles.pick} ${isShort ? styles.short : ""}`}
      aria-pressed={w.picked !== null}
      title={isShort ? `${w.name}. ${w.detail}` : undefined}
      onClick={pick}
    >
      <span className={styles.mark} aria-hidden="true" />
      <span className={styles.text}>
        <b>{w.name}</b>
        <span>
          {w.detail}
          {w.picked && !isShort && <span className={styles.picked}>{w.picked}</span>}
        </span>
      </span>
    </button>
  );
}
