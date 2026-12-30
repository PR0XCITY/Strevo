import { hideFind, parkFind, type FindView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Head } from "../components/Head";
import { Plank } from "../components/Plank";
import { useDesk } from "../desk";
import { shapeAt, type ShapeName } from "../shapes";
import { isDesktop } from "../window";
import styles from "./Inbox.module.css";

const SHAPES: ShapeName[] = ["small", "squat", "oval", "round", "rounded"];
const SCALE = isDesktop ? 0.42 : 0.3;

function FindRow({ find: f, shape }: { find: FindView; shape: ShapeName }) {
  const { view, act, say, openFind } = useDesk();

  async function hide() {
    if (await act(hideFind(view.day.date, f.id))) say("Gone for good.");
  }

  async function add() {
    if (!f.isIdea) openFind(f, "find");
    else if (await act(parkFind(view.day.date, f.id))) say(`Parked: ${f.title}`);
  }

  function visit() {
    openFind(f, "link");
  }

  return (
    <li className={styles.find}>
      <div className={styles.row}>
        <span className={styles.bottle}>
          <Bottle shape={shape} scale={SCALE} percent={0} />
        </span>
        <div className={styles.text}>
          <span className={styles.label}>{f.label}</span>
          <h2>{f.title}</h2>
          {f.detail && <p>{f.detail}</p>}
          <span className={styles.by}>
            {f.by}
            {f.link && (
              <button className={styles.visit} onClick={visit} aria-label={`Open the page of ${f.title}`}>
                Open the page
              </button>
            )}
          </span>
        </div>
        <div className={styles.buttons}>
          <Button kind="plain" aria-label={`Not for me: ${f.title}`} onClick={hide}>
            Not for me
          </Button>
          <Button aria-label={`${f.isIdea ? "Park it" : "Add to my plan"}: ${f.title}`} onClick={add}>
            {f.isIdea ? "Park it" : "Add to my plan"}
          </Button>
        </div>
      </div>
      <Plank />
    </li>
  );
}

function renderFind(f: FindView, k: number) {
  return <FindRow key={f.id} find={f} shape={shapeAt(SHAPES, k)} />;
}

export function Inbox() {
  const { view } = useDesk();
  const l = view.inbox.finds;
  return (
    <>
      <Head title="Found for you" line="Nothing here enters your day until you say so." />
      {l.length ? (
        <ul className={styles.finds}>{l.map(renderFind)}</ul>
      ) : (
        <div className={styles.empty}>
          <Plank />
          <p>Nothing new. Go do your thing.</p>
        </div>
      )}
      <p className={styles.note}>
        When you add one it becomes a deadline. Strevo checks that it fits, makes room for it and
        keeps it in your day until it is done.
      </p>
    </>
  );
}
