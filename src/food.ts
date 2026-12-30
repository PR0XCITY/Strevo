import { saveFoodLog, undoFood, type FoodView, type MealSlot, type Pick, type View } from "./api";
import { useDesk } from "./desk";
import type { ShapeName } from "./shapes";

export const SLOT_SHAPES: Record<MealSlot, ShapeName> = {
  breakfast: "small",
  lunch: "squat",
  snack: "rounded",
  dinner: "round",
  night: "tall",
};

export const IDEA_SHAPES: ShapeName[] = ["rounded", "small", "squat"];

export const ON_LIST = 3;

export function addPicks(l: Pick[], more: Pick[]) {
  const r = [...l];
  for (const p of more) {
    function isSame(x: Pick) {
      return x.key === p.key;
    }
    if (!r.some(isSame)) r.push(p);
  }
  return r;
}

export function picksIn(f: FoodView, slot: MealSlot): Pick[] {
  for (const s of f.slots) if (s.slot === slot) return s.items.map(pickOf);
  return [];
}

function pickOf({ key, qty }: Pick): Pick {
  return { key, qty };
}

export function slotName(f: FoodView, slot: MealSlot) {
  for (const s of f.slots) if (s.slot === slot) return s.name;
  return "";
}

export function slotWord(slot: MealSlot) {
  return slot === "night" ? "the night" : slot;
}

export function useFoodAct() {
  const { view, act, say } = useDesk();
  const d = view.day.date;

  return async function change(p: Promise<View>, text: string) {
    if (!(await act(p))) return false;
    function undo() {
      void act(undoFood(d));
    }
    say(text, undo);
    return true;
  };
}

export function useHadIt() {
  const { view } = useDesk();
  const change = useFoodAct();

  return function hadIt(slot: MealSlot, picks: Pick[]) {
    const name = view.food ? slotName(view.food, slot) : "";
    return change(saveFoodLog(view.day.date, slot, picks), `${name} is in`);
  };
}
