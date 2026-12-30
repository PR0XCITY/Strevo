import { useState, type ChangeEvent } from "react";
import { removeFood, removeMeal, saveFood, type FoodDraft, type FoodRow, type MealRow } from "../api";
import { Button } from "../components/Button";
import { FoodForm } from "../components/FoodForm";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { useFoodAct } from "../food";
import styles from "./FoodsSheet.module.css";
import sheets from "./sheets.module.css";

function FoodLine({ food: f, onEdit }: { food: FoodRow; onEdit: (f: FoodRow) => void }) {
  const { view } = useDesk();
  const change = useFoodAct();

  function edit() {
    onEdit(f);
  }

  function remove() {
    void change(removeFood(view.day.date, f.id), `${f.name} is removed`);
  }

  return (
    <div className={styles.row}>
      <span>
        <b>{f.name}</b>
        <span>
          {f.line}
          {f.isEstimate && ", an estimate"}
        </span>
      </span>
      <Button kind="plain" aria-label={`Edit ${f.name}`} onClick={edit}>
        Edit
      </Button>
      <Button kind="plain" aria-label={`Remove ${f.name}`} onClick={remove}>
        Remove
      </Button>
    </div>
  );
}

function MealLine({ meal: m }: { meal: MealRow }) {
  const { view, openMeal } = useDesk();
  const change = useFoodAct();

  function look() {
    openMeal(m.slot, m.picks);
  }

  function remove() {
    void change(removeMeal(view.day.date, m.id), `${m.name} is removed`);
  }

  return (
    <div className={styles.row}>
      <span>
        <b>{m.name}</b>
        <span>{m.line}</span>
      </span>
      {m.picks.length > 0 && view.food?.isOpen && (
        <Button kind="plain" aria-label={`Open ${m.name}`} onClick={look}>
          Open
        </Button>
      )}
      <Button kind="plain" aria-label={`Remove ${m.name}`} onClick={remove}>
        Remove
      </Button>
    </div>
  );
}

function renderMeal(m: MealRow) {
  return <MealLine key={m.id} meal={m} />;
}

export function FoodsSheet() {
  const { view, close } = useDesk();
  const change = useFoodAct();
  const [search, setSearch] = useState("");
  const [edited, setEdited] = useState<FoodRow | "new" | null>(null);
  const f = view.food;
  if (!f) return null;

  function type(e: ChangeEvent<HTMLInputElement>) {
    setSearch(e.target.value);
  }

  function addNew() {
    setEdited("new");
  }

  function goBack() {
    setEdited(null);
  }

  async function save(x: FoodDraft) {
    if (await change(saveFood(view.day.date, x), `${x.name} is saved`)) setEdited(null);
  }

  if (edited) {
    const isNew = edited === "new";
    return (
      <Sheet key="edit" title={isNew ? "New food" : "Edit food"} closeLabel="Back" onClose={goBack}>
        <FoodForm food={isNew ? null : edited} name={isNew ? search.trim() : ""} onSave={save} />
        {!isNew && <span className={sheets.muted}>Meals you already logged keep their numbers.</span>}
      </Sheet>
    );
  }

  const s = search.trim().toLowerCase();

  function isFound(x: { name: string; aka?: string[] }) {
    return [x.name, ...(x.aka ?? [])].join(" ").toLowerCase().includes(s);
  }

  function renderFood(x: FoodRow) {
    return <FoodLine key={x.id} food={x} onEdit={setEdited} />;
  }

  const foods = f.foods.filter(isFound);
  const meals = f.meals.filter(isFound);
  return (
    <Sheet key="list" title="All foods" isTall onClose={close}>
      <div className={styles.top}>
        <input
          type="text"
          aria-label="Search your foods"
          placeholder="Search your foods"
          maxLength={80}
          value={search}
          onChange={type}
        />
        <Button onClick={addNew}>New food</Button>
      </div>
      {meals.length > 0 && (
        <div>
          <h2>Meals</h2>
          {meals.map(renderMeal)}
        </div>
      )}
      {foods.length > 0 && (
        <div>
          <h2>Foods</h2>
          {foods.map(renderFood)}
        </div>
      )}
      {!foods.length && !meals.length && <span className={sheets.muted}>Nothing with that name.</span>}
    </Sheet>
  );
}
