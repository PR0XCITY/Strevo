import { setClaude } from "../api";
import { Button } from "../components/Button";
import { Chip } from "../components/Chip";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { useConnections } from "../connections";
import styles from "./sheets.module.css";

export function ClaudeSheet() {
  const { open, say } = useDesk();
  const { connections: c, change } = useConnections();

  function goBack() {
    open("settings");
  }

  function flip() {
    void change(setClaude(!c?.claude?.isOn));
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(c?.claude?.config ?? "");
      say("Copied.");
    } catch (e) {
      say(errorText(e));
    }
  }

  const k = c?.claude;
  return (
    <Sheet title="Connect Claude" closeLabel="Back" width={500} onClose={goBack}>
      <div>
        <div className={styles.section}>
          <span id="claude">
            <b>Let Claude read Strevo</b>
            <span>It can read your plan, your weight, your gym sets and your food, and leave suggestions. It cannot change anything.</span>
          </span>
          <div role="group" aria-labelledby="claude">
            <Chip name={k?.isOn ? "On" : "Off"} isOn={k?.isOn ?? false} onPick={flip} />
          </div>
        </div>
        {k?.isOn && (
          <>
            <div className={styles.section}>
              <span>
                <b>Add this to Claude Desktop</b>
                <span>
                  In Claude, open Settings, Developer, Edit Config. Put the block in that file, save
                  it, then quit Claude and open it again.
                </span>
              </span>
              <div>
                <Button onClick={copy}>Copy</Button>
              </div>
            </div>
            <pre className={styles.code} tabIndex={0}>
              {k.config}
            </pre>
            {k.file && (
              <span className={styles.muted}>
                The file is <span className={styles.file}>{k.file}</span>. If it already has
                servers, add only the strevo part to them.
              </span>
            )}
          </>
        )}
      </div>
      <span className={styles.muted}>
        What Claude reads is handled under your own Claude account. Strevo is not affiliated with
        Anthropic.
      </span>
    </Sheet>
  );
}
