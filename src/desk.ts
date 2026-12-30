import { createContext, useContext } from "react";
import type { BottleView, DueView, FindView, MealSlot, Pick, TaskForm, TaskView, View, WishList } from "./api";

export type SheetName = "add" | "task" | "remove" | "enjoy" | "deadline" | "review" | "settings" | "reward" | "wishes" | "workout" | "unlock" | "import" | "habits" | "pair" | "actions" | "runs" | "week" | "leave" | "pack" | "made" | "claude" | "find" | "link" | "suggestion" | "weight" | "gym" | "exercise" | "count" | "feedback" | "licences" | "erase" | "meal" | "foods" | "targets" | "foodfile" | "foodfound";

export interface MealPlan {
  slot: MealSlot;
  picks: Pick[];
}

export interface Desk {
  view: View;
  name: string;
  drops: number;
  parties: number;
  dropTask: string;
  held: TaskView | null;
  hold: (t: TaskView) => void;
  isFresh: boolean;
  act: (p: Promise<View>) => Promise<boolean>;
  pour: (t: TaskView, v: TaskView["value"]) => void;
  show: (date: string) => void;
  open: (s: SheetName) => void;
  close: () => void;
  say: (s: string, undo?: () => void) => void;
  edited: DueView | null;
  editDue: (d: DueView) => void;
  found: FindView | null;
  openFind: (f: FindView, sheet: "find" | "link") => void;
  focusOn: (t: TaskView) => void;
  bottle: BottleView["tier"];
  openWishes: (t: BottleView["tier"]) => void;
  addWish: (t: BottleView["tier"]) => void;
  exercise: string;
  openExercise: (id: string) => void;
  meal: MealPlan;
  openMeal: (slot: MealSlot, picks: Pick[]) => void;
  form: TaskForm | null;
  formFrom: SheetName | null;
  editTask: (f: TaskForm, from: SheetName | null) => void;
  removeTask: (f: TaskForm) => void;
}

export const DeskContext = createContext<Desk | null>(null);

export function useDesk(): Desk {
  const d = useContext(DeskContext);
  if (!d) throw new Error("no desk");
  return d;
}

export function errorText(e: unknown): string {
  return typeof e === "string" ? e : "Something went wrong. Try again.";
}

export function hasNoWish(l: WishList[], tier: BottleView["tier"]): boolean {
  for (const x of l) if (x.tier === tier) return x.isEmpty;
  return true;
}
