import { setCount } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import styles from "./sheets.module.css";

export function CountSheet() {
  const { close, say } = useDesk();

  async function answer(on: boolean) {
    close();
    try {
      await setCount(on);
    } catch (e) {
      say(errorText(e));
    }
  }

  function agree() {
    void answer(true);
  }

  function refuse() {
    void answer(false);
  }

  return (
    <Sheet title="Can Strevo count you?" onClose={refuse}>
      <p>Once a week it sends five facts, never your tasks.</p>
      <p className={styles.muted}>
        The version, the system, the week you installed it, how many days you used it, and which of
        four parts you use. No name and no id. Settings shows the exact message.
      </p>
      <div className={styles.pair}>
        <Button onClick={agree}>Yes</Button>
        <Button onClick={refuse}>No</Button>
      </div>
    </Sheet>
  );
}
