import { setWeightsOpen } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function UnlockSheet() {
  const { view, act, close } = useDesk();

  async function unlock() {
    if (await act(setWeightsOpen(view.day.date, true))) close();
  }

  return (
    <Sheet title="Unlock weights?" closeLabel="Cancel" onClose={close}>
      <p>Only do this if your doctor has cleared you for weights. Feeling good is not the same.</p>
      <div className={styles.buttons}>
        <Button kind="primary" onClick={unlock}>
          Yes, my doctor cleared me
        </Button>
        <Button data-first onClick={close}>
          Not yet
        </Button>
      </div>
    </Sheet>
  );
}
