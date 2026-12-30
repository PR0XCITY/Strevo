import { answerFood } from "../api";
import { Button } from "../components/Button";
import { ChangeList } from "../components/ChangeList";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { useFoodAct } from "../food";
import styles from "./Suggestion.module.css";

export function FoodFoundSheet() {
  const { view, act, close, say } = useDesk();
  const change = useFoodAct();
  const x = view.food?.found;

  if (!x) {
    return (
      <Sheet title="From Claude" onClose={close}>
        <p>There is nothing to look at.</p>
      </Sheet>
    );
  }

  const id = x.id;

  async function accept() {
    if (await change(answerFood(view.day.date, id, true), "Saved")) close();
  }

  async function reject() {
    if (!(await act(answerFood(view.day.date, id, false)))) return;
    close();
    say("Left out. Nothing changed.");
  }

  return (
    <Sheet title="From Claude" width={500} isTall={x.changes.length > 6} onClose={close}>
      {x.problem ? <p role="alert">{x.problem}</p> : <ChangeList changes={x.changes} />}
      <div className={styles.buttons}>
        {!x.problem && (
          <Button kind="main" onClick={accept}>
            Save it
          </Button>
        )}
        <Button data-first onClick={reject}>
          Leave it out
        </Button>
        {x.more > 0 && <span>{x.more} more waiting</span>}
      </div>
    </Sheet>
  );
}
