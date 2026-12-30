import { useState, type SyntheticEvent } from "react";
import { saveTarget, setFoodPlace, type FoodPlace, type FoodTarget } from "../api";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { NumberField } from "../components/NumberField";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { useFoodAct } from "../food";
import { readNumber, writeNumber } from "../numbers";
import styles from "../components/FoodForm.module.css";
import sheets from "./sheets.module.css";

const PLACES = ["Away from home", "At home"];
const FIELDS = [
  { key: "kcal", name: "Energy", unit: "kcal" },
  { key: "least", name: "Never under", unit: "kcal" },
  { key: "protein", name: "Protein", unit: "g" },
  { key: "fibre", name: "Fibre", unit: "g" },
] as const;

type Key = (typeof FIELDS)[number]["key"];

function TargetForm({ place, target: t }: { place: FoodPlace; target: FoodTarget | null }) {
  const { view, close } = useDesk();
  const change = useFoodAct();
  const [text, setText] = useState<Record<Key, string>>({
    kcal: writeNumber(t?.kcal ?? null),
    least: writeNumber(t?.least ?? null),
    protein: writeNumber(t?.protein ?? null),
    fibre: writeNumber(t?.fibre ?? null),
  });

  const kcal = readNumber(text.kcal);
  const protein = readNumber(text.protein);
  const least = readNumber(text.least);
  const fibre = readNumber(text.fibre);
  const isReady =
    kcal !== null &&
    protein !== null &&
    (least !== null || !text.least.trim()) &&
    (fibre !== null || !text.fibre.trim());

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (kcal === null || protein === null) return;
    const { proteinTop, fat } = t ?? {};
    const x: FoodTarget = { kcal, protein };
    if (least !== null) x.least = least;
    if (fibre !== null) x.fibre = fibre;
    if (fat !== undefined) x.fat = fat;
    if (proteinTop !== undefined && proteinTop >= protein) x.proteinTop = proteinTop;
    if (await change(saveTarget(view.day.date, place, x), "Targets saved")) close();
  }

  function renderField(k: (typeof FIELDS)[number]) {
    function type(s: string) {
      setText({ ...text, [k.key]: s });
    }
    return <NumberField key={k.key} name={k.name} unit={k.unit} value={text[k.key]} onChange={type} />;
  }

  return (
    <form className={sheets.form} onSubmit={save}>
      <div className={styles.fields}>{FIELDS.map(renderField)}</div>
      <span className={sheets.muted}>
        Strevo works nothing out for you. Use what your doctor or your own plan says.{" "}
        {view.food && `A day needs at least ${view.food.targets.leastKcal.toLocaleString("en")} kcal.`}
      </span>
      <Button kind="main" isWide type="submit" disabled={!isReady}>
        Save
      </Button>
    </form>
  );
}

export function TargetsSheet() {
  const { view, act, close } = useDesk();
  const t = view.food?.targets;
  const [isHome, setHome] = useState(t?.isHome ?? false);
  if (!t) return null;

  function move(n: string) {
    void act(setFoodPlace(view.day.date, n === PLACES[1]));
    setHome(n === PLACES[1]);
  }

  function pick(n: string) {
    setHome(n === PLACES[1]);
  }

  const place = isHome ? "home" : "college";
  return (
    <Sheet title="Your targets" onClose={close}>
      <div className={styles.group}>
        <b>You are</b>
        <ChipRow label="You are" names={PLACES} picked={PLACES[t.isHome ? 1 : 0] ?? ""} onPick={move} />
      </div>
      {!PLACES.includes(t.place) && <span className={sheets.muted}>{t.place}.</span>}
      <div className={styles.group}>
        <b>Targets for</b>
        <ChipRow label="Targets for" names={PLACES} picked={PLACES[isHome ? 1 : 0] ?? ""} onPick={pick} />
      </div>
      <TargetForm key={place} place={place} target={t[place]} />
    </Sheet>
  );
}
