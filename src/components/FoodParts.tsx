import { useState } from "react";
import type { FoodChip, MealIdea, SumView } from "../api";
import { useDesk } from "../desk";
import { addPicks, IDEA_SHAPES, ON_LIST, picksIn, useHadIt } from "../food";
import { shapeAt } from "../shapes";
import { isDesktop } from "../window";
import { Bottle } from "./Bottle";
import { Button } from "./Button";
import { Chip } from "./Chip";
import styles from "./FoodParts.module.css";

const TINY = 0.3;

function renderSum(s: SumView) {
  return (
    <div key={s.name} className={styles.sum}>
      <span>{s.name}</span>
      <span>
        <b>{s.now}</b> {s.of}
      </span>
      <div className={styles.bar}>
        <i style={{ width: `${s.percent}%` }} />
      </div>
    </div>
  );
}

export function FoodSums() {
  const { view, open } = useDesk();
  const f = view.food;
  if (!f) return null;

  function openTargets() {
    open("targets");
  }

  const t = f.targets.isHome ? f.targets.home : f.targets.college;
  return (
    <section>
      <h2>{f.sumsTitle}</h2>
      {f.sums.map(renderSum)}
      {f.floor && <p>{f.floor}</p>}
      <p className={styles.note}>{f.note}</p>
      {!t && (
        <Button className={styles.gap} onClick={openTargets}>
          Set your targets
        </Button>
      )}
    </section>
  );
}

function IdeaRow({ idea: i, at }: { idea: MealIdea; at: number }) {
  const { openMeal } = useDesk();
  const hadIt = useHadIt();

  function change() {
    openMeal(i.slot, i.picks);
  }

  function log() {
    void hadIt(i.slot, i.picks);
  }

  const detail = [i.reason, i.foods].filter(Boolean).join(": ");
  if (!isDesktop) {
    return (
      <div className={styles.idea}>
        <button className={styles.text} aria-label={`Change ${i.name}`} onClick={change}>
          <b>{i.name}</b>
          <span>{i.numbers}</span>
          {i.reason && <span>{i.reason}</span>}
        </button>
        <Button aria-label={`Had it, ${i.name}`} onClick={log}>
          Had it
        </Button>
      </div>
    );
  }
  return (
    <div className={styles.idea}>
      <span className={styles.tiny}>
        <Bottle shape={shapeAt(IDEA_SHAPES, at)} scale={TINY} percent={0} isLit={at === 0} />
      </span>
      <span className={styles.text} title={`${i.name}. ${detail}`}>
        <b>{i.name}</b>
        <span>{detail}</span>
      </span>
      <span className={styles.numbers}>{i.numbers}</span>
      <Button kind="plain" aria-label={`Change ${i.name}`} onClick={change}>
        Change
      </Button>
      <Button aria-label={`Had it, ${i.name}`} onClick={log}>
        Had it
      </Button>
    </div>
  );
}

function renderIdea(i: MealIdea, k: number) {
  return <IdeaRow key={i.id} idea={i} at={k} />;
}

export function FoodIdeas() {
  const { view } = useDesk();
  const f = view.food;
  const [from, setFrom] = useState({ slot: f?.next, at: 0 });
  if (!f) return null;

  if (!f.next) {
    return f.offer ? (
      <section>
        <h2>Room for a little more</h2>
        <p>{f.offer.line}</p>
        {f.offer.idea && renderIdea(f.offer.idea, 0)}
      </section>
    ) : null;
  }

  const at = from.slot === f.next && from.at < f.ideas.length ? from.at : 0;

  function showOthers() {
    const n = at + ON_LIST;
    setFrom({ slot: f?.next, at: n < (f?.ideas.length ?? 0) ? n : 0 });
  }

  return (
    <section>
      <div className={styles.top}>
        <h2>{f.heading}</h2>
        {f.ideas.length > ON_LIST && (
          <Button kind="plain" onClick={showOthers}>
            Show others
          </Button>
        )}
      </div>
      {f.ideas.slice(at, at + ON_LIST).map(renderIdea)}
      {f.quiet && <p>{f.quiet}</p>}
      {f.offer && (
        <div className={styles.offer}>
          <p>{f.offer.line}</p>
          {f.offer.idea && renderIdea(f.offer.idea, 0)}
        </div>
      )}
    </section>
  );
}

function UsualChip({ chip: c }: { chip: FoodChip }) {
  const { view, openMeal } = useDesk();

  function pick() {
    const f = view.food;
    if (!f) return;
    const slot = f.next ?? "night";
    openMeal(slot, addPicks(picksIn(f, slot), c.picks));
  }

  return <Chip name={c.name} isOn={false} onPick={pick} />;
}

function renderChip(c: FoodChip, k: number) {
  return <UsualChip key={k} chip={c} />;
}

export function FoodList() {
  const { view, open } = useDesk();
  const f = view.food;
  if (!f) return null;

  function openFoods() {
    open("foods");
  }

  function openTargets() {
    open("targets");
  }

  function openFile() {
    open("foodfile");
  }

  const isToday = view.day.date === view.today;
  return (
    <section>
      <div className={styles.top}>
        <h3>{isToday ? "What you usually have" : "Your foods"}</h3>
        <div className={styles.links}>
          <Button kind="plain" onClick={openTargets}>
            Your targets
          </Button>
          <Button kind="plain" onClick={openFile}>
            Update with JSON
          </Button>
        </div>
      </div>
      <div className={styles.chips}>
        {isToday && f.chips.map(renderChip)}
        <Chip name="All foods" isOn={false} onPick={openFoods} />
      </div>
    </section>
  );
}

export function FoodFound() {
  const { view, open } = useDesk();
  const x = view.food?.found;
  if (!x) return null;

  function look() {
    open("foodfound");
  }

  return (
    <div className={styles.found}>
      <span>Claude left a suggestion. {x.title}</span>
      <Button onClick={look}>Look at it</Button>
    </div>
  );
}
