import { useEffect, useRef, useState, type ChangeEvent, type SyntheticEvent } from "react";
import {
  saveFood,
  saveFoodLog,
  saveMeal,
  weighMeal,
  type FoodChip,
  type FoodDraft,
  type FoodItemView,
  type FoodView,
  type MealVerdict,
  type Pick,
  type View,
} from "../api";
import { Button } from "../components/Button";
import { Chip } from "../components/Chip";
import { FoodForm } from "../components/FoodForm";
import { Sheet } from "../components/Sheet";
import { Stepper } from "../components/Stepper";
import { errorText, useDesk } from "../desk";
import { addPicks, slotName, slotWord, useFoodAct } from "../food";
import styles from "./MealSheet.module.css";

const ON_TOP = 9;
const MOST_FOUND = 12;
const MOST_QTY = 100;

function keyOf(p: Pick) {
  return p.key;
}

function itemsOf(f: FoodView) {
  const m = new Map<string, FoodItemView>();
  for (const s of f.slots) for (const i of s.items) m.set(i.key, i);
  for (const x of f.foods) m.set(x.id, { key: x.id, name: x.name, unit: x.unit, step: x.step, qty: 1 });
  return m;
}

function startingChips(f: FoodView, picks: Pick[]) {
  const l: FoodChip[] = [];
  const items = itemsOf(f);
  const keys = picks.map(keyOf);
  for (const k of keys) l.push({ name: items.get(k)?.name ?? k, picks: [{ key: k, qty: 1 }] });
  for (const c of f.chips) {
    const isThere = c.picks.length === 1 && keys.includes(c.picks[0]?.key ?? "");
    if (!isThere && l.length < Math.max(ON_TOP, keys.length)) l.push(c);
  }
  return l;
}

function searchFoods(f: FoodView, s: string) {
  const l: FoodChip[] = [];
  for (const x of f.foods) {
    const names = [x.name, ...x.aka].join(" ").toLowerCase();
    if (names.includes(s)) l.push({ name: x.name, picks: [{ key: x.id, qty: 1 }] });
  }
  for (const m of f.meals) if (m.picks.length && m.name.toLowerCase().includes(s)) l.push(m);
  return l.slice(0, MOST_FOUND);
}

interface RowProps {
  item: FoodItemView;
  onChange: (key: string, qty: number) => void;
}

function PickRow({ item: i, onChange }: RowProps) {
  function change(n: number) {
    onChange(i.key, Math.round(n * 100) / 100);
  }
  return (
    <div className={styles.row}>
      <span>
        <b>{i.name}</b>
        <span>{i.unit === "1" ? "each" : i.unit}</span>
      </span>
      <Stepper what={i.name} unit="" value={i.qty} least={0} most={MOST_QTY} step={i.step} onChange={change} />
    </div>
  );
}

export function MealSheet() {
  const { view, meal, act, close, say } = useDesk();
  const change = useFoodAct();
  const [picks, setPicks] = useState(meal.picks);
  const [search, setSearch] = useState("");
  const [isNew, setNew] = useState(false);
  const [mealName, setMealName] = useState<string | null>(null);
  const [verdict, setVerdict] = useState<MealVerdict | null>(null);
  const f = view.food;
  const [chips, setChips] = useState(f ? startingChips(f, meal.picks) : []);
  const [items, setItems] = useState(f ? itemsOf(f) : new Map<string, FoodItemView>());
  const turn = useRef(0);
  const d = view.day.date;

  useEffect(
    function weigh() {
      const n = ++turn.current;
      function keep(v: MealVerdict) {
        if (n === turn.current) setVerdict(v);
      }
      function fail(e: unknown) {
        if (n === turn.current) say(errorText(e));
      }
      weighMeal(d, meal.slot, picks).then(keep, fail);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [picks, d, meal.slot],
  );

  if (!f) return null;

  const name = slotName(f, meal.slot);
  const word = slotWord(meal.slot);

  function type(e: ChangeEvent<HTMLInputElement>) {
    setSearch(e.target.value);
  }

  function typeMeal(e: ChangeEvent<HTMLInputElement>) {
    setMealName(e.target.value);
  }

  function setAmount(key: string, qty: number) {
    const l: Pick[] = [];
    for (const p of picks) if (p.key !== key) l.push(p);
      else if (qty > 0) l.push({ key, qty });
    setPicks(l);
  }

  function openNew() {
    setNew(true);
  }

  function leaveNew() {
    setNew(false);
  }

  async function addFood(x: FoodDraft) {
    let made: FoodItemView | null = null;
    const known = new Set(items.keys());
    function find(v: View) {
      if (v.food) for (const [k, i] of itemsOf(v.food)) if (!known.has(k)) made = i;
      if (v.food) setItems(new Map([...items, ...itemsOf(v.food)]));
      return v;
    }
    if (!(await act(saveFood(d, x).then(find)))) return;
    setNew(false);
    setSearch("");
    if (made) {
      const i: FoodItemView = made;
      setPicks([...picks, { key: i.key, qty: 1 }]);
      setChips([{ name: i.name, picks: [{ key: i.key, qty: 1 }] }, ...chips]);
    }
  }

  async function save() {
    const text = picks.length ? `${name} is in` : `${name} is empty again`;
    if (await change(saveFoodLog(d, meal.slot, picks), text)) close();
  }

  function askName() {
    setMealName("");
  }

  async function keepMeal(e: SyntheticEvent) {
    e.preventDefault();
    const n = mealName?.trim();
    if (n && (await change(saveMeal(d, n, meal.slot, picks), `${n} is saved as a meal`))) setMealName(null);
  }

  const keys = picks.map(keyOf);

  function renderChip(c: FoodChip, k: number) {
    function isIn(p: Pick) {
      return keys.includes(p.key);
    }
    function isOut(p: Pick) {
      return !c.picks.map(keyOf).includes(p.key);
    }
    const isOn = c.picks.every(isIn);
    function flip() {
      setPicks(isOn ? picks.filter(isOut) : addPicks(picks, c.picks));
    }
    return <Chip key={`${c.name}-${k}`} name={c.name} isOn={isOn} onPick={flip} />;
  }

  function renderPick(p: Pick) {
    const i = items.get(p.key);
    return i && <PickRow key={p.key} item={{ ...i, qty: p.qty }} onChange={setAmount} />;
  }

  if (isNew) {
    return (
      <Sheet key="new" title="New food" closeLabel="Back" onClose={leaveNew}>
        <FoodForm food={null} name={search.trim()} onSave={addFood} />
      </Sheet>
    );
  }

  const s = search.trim().toLowerCase();
  const shown = s ? searchFoods(f, s) : chips;
  const wasLogged = f.slots.some(isThisLogged);
  function isThisLogged(x: { slot: string; isFull: boolean }) {
    return x.slot === meal.slot && x.isFull;
  }

  return (
    <Sheet key="log" title={wasLogged ? `Change ${word}` : `Log ${word}`} closeLabel="Cancel" onClose={close}>
      <input
        type="text"
        aria-label="Search what you ate"
        placeholder="Search what you ate"
        maxLength={80}
        value={search}
        onChange={type}
      />
      <div className={styles.chips} role="group" aria-label="Foods">
        {shown.map(renderChip)}
        {s && !shown.length && <span className={styles.none}>Nothing with that name.</span>}
        <Chip name="New food" isOn={false} onPick={openNew} />
      </div>
      {picks.length > 0 && <div>{picks.map(renderPick)}</div>}
      {picks.length > 0 && verdict && (
        <div className={styles.total} role="status">
          <b>{verdict.total}</b>
          {verdict.hint && <span>{verdict.hint}</span>}
        </div>
      )}
      {mealName === null ? (
        <div className={styles.buttons}>
          <Button kind="main" isWide disabled={!picks.length && !wasLogged} onClick={save}>
            {picks.length || !wasLogged ? `Save ${word}` : `Take ${word} back`}
          </Button>
          {picks.length > 0 && (
            <Button kind="plain" onClick={askName}>
              Save as a meal
            </Button>
          )}
        </div>
      ) : (
        <form className={styles.buttons} onSubmit={keepMeal}>
          <input
            autoFocus
            aria-label="Name of the meal"
            placeholder="What do you call it?"
            maxLength={80}
            value={mealName}
            onChange={typeMeal}
          />
          <Button type="submit" className={styles.keep} disabled={!mealName.trim()}>
            Save as a meal
          </Button>
        </form>
      )}
    </Sheet>
  );
}
