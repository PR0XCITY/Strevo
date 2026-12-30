import { useEffect, useState } from "react";
import { readRequest } from "../api";
import { errorText, useDesk } from "../desk";
import type { PickedFile } from "../file";
import sheets from "../sheets/sheets.module.css";
import { Button } from "./Button";
import { FileProblem } from "./FileProblem";
import { ImportPreview } from "./ImportPreview";
import styles from "./MadeForYou.module.css";

export function MadeForYou({ picked: p }: { picked: PickedFile }) {
  const { say } = useDesk();
  const [request, setRequest] = useState("");
  const [isShown, setShown] = useState(false);

  useEffect(
    function read() {
      function fail(e: unknown) {
        say(errorText(e));
      }
      readRequest().then(setRequest, fail);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [],
  );

  async function copy() {
    try {
      await navigator.clipboard.writeText(request);
      say("Copied. Paste it into an AI chat and add your photos.");
    } catch (e) {
      say(errorText(e));
    }
  }

  function flip() {
    setShown(!isShown);
  }

  if (p.file) {
    return (
      <>
        <ImportPreview preview={p.file} parts={p.parts} onParts={p.setParts} />
        <span>
          <Button kind="plain" className={styles.edge} disabled={p.isBusy} onClick={p.choose}>
            Choose another file
          </Button>
        </span>
      </>
    );
  }

  return (
    <>
      <ol className={styles.steps}>
        <li>
          <b>Copy the request</b>
          <p>It tells the AI what to read from your photos and how to write the file.</p>
          <div className={styles.buttons}>
            <Button disabled={!request} onClick={copy}>
              Copy the request
            </Button>
            <Button kind="plain" aria-expanded={isShown} onClick={flip}>
              {isShown ? "Hide it" : "See what it says"}
            </Button>
          </div>
          {isShown && (
            <pre className={`${sheets.code} ${styles.request}`} tabIndex={0}>
              {request}
            </pre>
          )}
        </li>
        <li>
          <b>Paste it into any AI chat, with your photos</b>
          <p>Add photos of your timetable and your exam calendar.</p>
          <p className={styles.mark}>The photos go to the AI you pick, not to Strevo.</p>
        </li>
        <li>
          <b>Bring the file back</b>
          <p>Save the file it gives you, then choose it here. You see what is inside first.</p>
          <div className={styles.buttons}>
            <Button disabled={p.isBusy} onClick={p.choose}>
              Choose file
            </Button>
          </div>
        </li>
      </ol>
      <FileProblem problem={p.problem} />
    </>
  );
}
