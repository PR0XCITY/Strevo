import { eraseEverything, exportFile } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { useLink } from "../link";
import { isDesktop, thisDevice } from "../window";
import styles from "./sheets.module.css";

export function EraseSheet() {
  const { act, open, close, say } = useDesk();
  const { link } = useLink();

  function goBack() {
    open("settings");
  }

  async function save() {
    try {
      const n = await exportFile();
      if (n !== null) say(n ? `Saved as ${n}` : "Saved.");
    } catch (e) {
      say(errorText(e));
    }
  }

  async function erase() {
    if (!(await act(eraseEverything()))) return;
    close();
    say("Everything is deleted.");
  }

  return (
    <Sheet title="Delete everything?" closeLabel="Back" onClose={goBack}>
      <p>
        Your plan, logs, rewards, settings and all backups on {thisDevice} are deleted. This cannot
        be undone.
      </p>
      {link && link.devices.length > 0 && (
        <p className={styles.muted}>
          Your {isDesktop ? "phone" : "PC"} keeps its own copy and is no longer connected.
        </p>
      )}
      <div className={styles.buttons}>
        <Button data-first onClick={goBack}>
          Keep it
        </Button>
        <Button onClick={save}>Save a copy first</Button>
        <Button kind="plain" onClick={erase}>
          Delete everything
        </Button>
      </div>
    </Sheet>
  );
}
