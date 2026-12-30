import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import type { FoodDraft } from "../api";
import { readNumber, writeNumber } from "../numbers";
import sheets from "../sheets/sheets.module.css";
import { Button } from "./Button";
import { ChipRow } from "./Chip";
import styles from "./FoodForm.module.css";
import { NumberField } from "./NumberField";

const STEPS = ["0.25", "0.5", "1"];
const NUTRIENTS = [
  { key: "protein", name: "Protein" },
  { key: "fat", name: "Fat" },
  { key: "carb", name: "Carbs" },
  { key: "fibre", name: "Fibre" },
] as const;
const KINDS = [
  { name: "Fried", tags: ["fried"] },
  { name: "Whole egg", tags: ["egg"] },
  { name: "Egg white", tags: ["egg", "lean"] },
];
const NEW: FoodDraft = {
  id: null,
  name: "",
  unit: "",
  step: 0.5,
  kcal: 0,
  protein: 0,
  fat: 0,
  carb: 0,
  fibre: 0,
  tags: [],
};

type Key = (typeof NUTRIENTS)[number]["key"];

function kindsOf(tags: string[]) {
  const r: string[] = [];
  if (tags.includes("fried")) r.push("Fried");
  if (tags.includes("egg")) r.push(tags.includes("lean") ? "Egg white" : "Whole egg");
  return r;
}

function nameOf(k: { name: string }) {
  return k.name;
}

interface Props {
  food: FoodDraft | null;
  name?: string;
  onSave: (d: FoodDraft) => void;
}

export function FoodForm({ food, name: start = "", onSave }: Props) {
  const f = food ?? NEW;
  const [name, setName] = useState(food ? f.name : start);
  const [unit, setUnit] = useState(f.unit);
  const [kcal, setKcal] = useState(food ? writeNumber(f.kcal) : "");
  const [step, setStep] = useState(String(f.step));
  const [kinds, setKinds] = useState(kindsOf(f.tags));
  const [grams, setGrams] = useState<Record<Key, string>>({
    protein: writeNumber(f.protein || null),
    fat: writeNumber(f.fat || null),
    carb: writeNumber(f.carb || null),
    fibre: writeNumber(f.fibre || null),
  });

  function typeName(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function typeUnit(e: ChangeEvent<HTMLInputElement>) {
    setUnit(e.target.value);
  }

  function pickKind(n: string) {
    if (kinds.includes(n)) {
      setKinds(kinds.filter(isOther));
      return;
    }
    const isEgg = n !== "Fried";
    setKinds([...kinds.filter(isKept), n]);
    function isKept(k: string) {
      return !isEgg || k === "Fried";
    }
    function isOther(k: string) {
      return k !== n;
    }
  }

  function isFine(k: { key: Key }) {
    return !grams[k.key].trim() || readNumber(grams[k.key]) !== null;
  }

  const energy = readNumber(kcal);
  const isReady = name.trim() && unit.trim() && energy !== null && NUTRIENTS.every(isFine);

  function save(e: SyntheticEvent) {
    e.preventDefault();
    if (energy === null) return;
    const own = ["fried", "egg", "lean", "estimate"];
    const tags: string[] = [];
    for (const t of f.tags) if (!own.includes(t)) tags.push(t);
    for (const k of KINDS) if (kinds.includes(k.name)) tags.push(...k.tags);
    onSave({
      id: f.id,
      name: name.trim(),
      unit: unit.trim(),
      step: Number(step),
      kcal: energy,
      protein: readNumber(grams.protein) ?? 0,
      fat: readNumber(grams.fat) ?? 0,
      carb: readNumber(grams.carb) ?? 0,
      fibre: readNumber(grams.fibre) ?? 0,
      tags,
    });
  }

  function renderField(k: (typeof NUTRIENTS)[number]) {
    function type(s: string) {
      setGrams({ ...grams, [k.key]: s });
    }
    return <NumberField key={k.key} name={k.name} unit="g" value={grams[k.key]} onChange={type} />;
  }

  const steps = STEPS.includes(String(f.step)) ? STEPS : [...STEPS, String(f.step)];
  return (
    <form className={sheets.form} onSubmit={save}>
      <input
        data-first
        aria-label="Name"
        placeholder="What is it called?"
        maxLength={80}
        value={name}
        onChange={typeName}
      />
      <div className={styles.fields}>
        <label className={styles.unit}>
          <span>One is</span>
          <input
            placeholder="1 bowl, 100 g, 1"
            maxLength={30}
            autoComplete="off"
            value={unit}
            onChange={typeUnit}
          />
        </label>
        <NumberField name="Energy in one" unit="kcal" value={kcal} onChange={setKcal} />
      </div>
      <span className={sheets.muted}>The rest can stay empty.</span>
      <div className={styles.grams}>{NUTRIENTS.map(renderField)}</div>
      <div className={styles.group}>
        <b>Plus and minus change it by</b>
        <ChipRow label="Plus and minus change it by" names={steps} picked={step} onPick={setStep} />
      </div>
      <div className={styles.group}>
        <b>It is</b>
        <ChipRow label="It is" names={KINDS.map(nameOf)} picked={kinds} onPick={pickKind} />
      </div>
      <Button kind="main" isWide type="submit" disabled={!isReady}>
        Save
      </Button>
    </form>
  );
}
