import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { addIdea, dropIdea, type IdeaView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Head } from "../components/Head";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import { measureShelf, shapeAt, type ShapeName } from "../shapes";
import styles from "./Parked.module.css";

const SCALE = 0.66;
const ON_SHELF = 3;
const SHAPES: ShapeName[] = ["small", "squat", "oval", "round", "tall", "rounded"];

function IdeaBottle({ idea: i, shape }: { idea: IdeaView; shape: ShapeName }) {
  const { view, act } = useDesk();
  function drop() {
    void act(dropIdea(view.day.date, i.id));
  }
  return (
    <div className={styles.idea}>
      <Stand>
        <span className={styles.glass}>
          <Bottle shape={shape} scale={SCALE} percent={0} />
        </span>
      </Stand>
      <RackLabel>
        <b title={i.name}>{i.name}</b>
        <span className={styles.detail}>{i.detail}</span>
      </RackLabel>
      <Button kind="plain" className={styles.drop} aria-label={`Drop ${i.name}`} onClick={drop}>
        Drop it
      </Button>
    </div>
  );
}

function shapeFor(k: number) {
  return shapeAt(SHAPES, k);
}

export function Parked() {
  const { view, act } = useDesk();
  const [draft, setDraft] = useState("");

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft(e.target.value);
  }

  async function park(e: SyntheticEvent) {
    e.preventDefault();
    if (draft.trim() && (await act(addIdea(view.day.date, draft)))) setDraft("");
  }

  const shelves = [];
  for (let k = 0; k < Math.max(1, view.ideas.length); k += ON_SHELF) {
    const l = view.ideas.slice(k, k + ON_SHELF);
    const shapes = l.map(function pick(_, i) {
      return shapeFor(k + i);
    });
    shelves.push(
      <Rack key={k} height={measureShelf(shapes, SCALE)} className={styles.shelf}>
        {l.map(function render(i, n) {
          return <IdeaBottle key={i.id} idea={i} shape={shapeFor(k + n)} />;
        })}
      </Rack>,
    );
  }

  return (
    <>
      <Head title="Good ideas, not now" line={view.ideasLine}>
        <form className={styles.form} onSubmit={park}>
          <input
            aria-label="New idea"
            placeholder="A new idea? Cork it here"
            maxLength={200}
            value={draft}
            onChange={type}
          />
          <Button kind="main" type="submit">
            Park it
          </Button>
        </form>
      </Head>
      {shelves}
      {!view.ideas.length && <p className={styles.empty}>Nothing parked yet.</p>}
    </>
  );
}
