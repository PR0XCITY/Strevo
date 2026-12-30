import { setWeightsOpen } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function UnlockSheet() {
  const { view, act, close } = useDesk();

  const w = view.workout;

  async function unlock() {
    if (await act(setWeightsOpen(view.day.date, true))) close();
  }

  async function lock() {
    if (await act(setWeightsOpen(view.day.date, false))) close();
  }

  if (!view.gym.isLocked) {
    return (
      <Sheet title="Lock weights again?" closeLabel="Cancel" onClose={close}>
        <p>Your sets stay. New ones wait until you unlock weights again.</p>
        <div className={styles.buttons}>
          <Button kind="main" onClick={lock}>
            Lock them
          </Button>
          <Button data-first onClick={close}>
            Keep them open
          </Button>
        </div>
      </Sheet>
    );
  }

  return (
    <Sheet title="Unlock weights?" closeLabel="Cancel" onClose={close}>
      <p>Only do this if your doctor has cleared you for weights. Feeling good is not the same.</p>
      {w?.lockNote && <p className={styles.muted}>{w.lockNote}</p>}
      {w && w.avoid.length > 0 && (
        <p className={styles.muted}>Still off the list after that: {w.avoid.join(", ")}.</p>
      )}
      <div className={styles.buttons}>
        <Button kind="main" onClick={unlock}>
          Yes, my doctor cleared me
        </Button>
        <Button data-first onClick={close}>
          Not yet
        </Button>
      </div>
    </Sheet>
  );
}
