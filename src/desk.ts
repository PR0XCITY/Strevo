import { createContext, useContext } from "react";
import type { DueView, TaskForm, TaskView, View } from "./api";

export type SheetName = "add" | "task" | "remove" | "enjoy" | "deadline" | "review" | "settings" | "rewards" | "workout" | "unlock" | "import";

export interface Desk {
  view: View;
  drops: number;
  parties: number;
  isFresh: boolean;
  act: (p: Promise<View>) => Promise<boolean>;
  pour: (t: TaskView, v: TaskView["value"]) => void;
  show: (date: string) => void;
  open: (s: SheetName) => void;
  close: () => void;
  say: (s: string, undo?: () => void) => void;
  edited: DueView | null;
  editDue: (d: DueView) => void;
  focusOn: (t: TaskView) => void;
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
