import type { SheetName } from "../desk";
import { AddSheet } from "./AddSheet";
import { ImportSheet } from "./ImportSheet";
import { RewardsSheet } from "./RewardsSheet";
import { SettingsSheet } from "./SettingsSheet";
import { UnlockSheet } from "./UnlockSheet";
import { WorkoutSheet } from "./WorkoutSheet";

const SHEETS = {
  add: AddSheet,
  settings: SettingsSheet,
  rewards: RewardsSheet,
  workout: WorkoutSheet,
  unlock: UnlockSheet,
  import: ImportSheet,
};

export function Sheets({ name }: { name: SheetName }) {
  const S = SHEETS[name];
  return <S key={name} />;
}
