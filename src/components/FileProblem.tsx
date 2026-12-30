import { errorText, useDesk } from "../desk";
import { Button } from "./Button";
import styles from "./MadeForYou.module.css";

export function FileProblem({ problem }: { problem: string }) {
  const { say } = useDesk();
  if (!problem) return null;

  async function copy() {
    const t = `Strevo could not use the file. This is the first problem it found:\n\n${problem}\n\nFix it, check the rest of the file against the rules again, and give me the whole file once more.`;
    try {
      await navigator.clipboard.writeText(t);
      say("Copied. Paste it back into the same chat.");
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <div className={styles.problem} role="alert">
      <p>{problem} Nothing was changed.</p>
      <Button onClick={copy}>Copy the problem</Button>
    </div>
  );
}
