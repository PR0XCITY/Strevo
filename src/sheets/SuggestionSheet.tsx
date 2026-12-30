import { answerProposal, type SuggestedDay } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./Suggestion.module.css";

function renderLine(s: string) {
  return <span key={s}>{s}</span>;
}

function renderRow(r: SuggestedDay) {
  return (
    <tr key={r.short} className={r.isChanged ? styles.changed : ""}>
      <th scope="row">{r.short}</th>
      <td>
        <b>{r.before}</b>
        <span>{r.beforeDetail}</span>
        {r.beforeExercises.map(renderLine)}
      </td>
      <td>
        <b>{r.isChanged ? r.after : "Same"}</b>
        <span>{r.isChanged && r.afterDetail}</span>
        {r.isChanged && r.afterExercises.map(renderLine)}
      </td>
    </tr>
  );
}

export function SuggestionSheet() {
  const { view, act, close, say } = useDesk();
  const s = view.suggestion;

  async function answer(accept: boolean) {
    if (!s || !(await act(answerProposal(view.day.date, s.id, accept)))) return;
    close();
    say(accept ? "That is your week now." : "Your week stays as it was.");
  }

  function accept() {
    void answer(true);
  }

  function reject() {
    void answer(false);
  }

  function hasExercises(r: SuggestedDay) {
    return r.isChanged && r.afterExercises.length > 0;
  }

  if (!s) {
    return (
      <Sheet title="A week from Claude" onClose={close}>
        <p>There is nothing to look at.</p>
      </Sheet>
    );
  }

  return (
    <Sheet title="A week from Claude" width={500} onClose={close}>
      <table className={styles.week}>
        <thead>
          <tr>
            <td />
            <th scope="col">Now</th>
            <th scope="col">After</th>
          </tr>
        </thead>
        <tbody>{s.rows.map(renderRow)}</tbody>
      </table>
      {s.rows.some(hasExercises) && (
        <span className={styles.note}>Exercises you do not have yet join your list.</span>
      )}
      <div className={styles.buttons}>
        <Button kind="main" onClick={accept}>
          Use this week
        </Button>
        <Button data-first onClick={reject}>
          Keep mine
        </Button>
        {s.more > 0 && <span>{s.more} older {s.more === 1 ? "one" : "ones"} waiting</span>}
      </div>
    </Sheet>
  );
}
