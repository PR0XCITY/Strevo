import { useDesk, type SheetName } from "../desk";
import { AddReward, AddSheet } from "./AddSheet";
import { DeadlineSheet } from "./DeadlineSheet";
import { ImportSheet } from "./ImportSheet";
import { ReviewSheet } from "./ReviewSheet";
import { RewardsSheet } from "./RewardsSheet";
import { SettingsSheet } from "./SettingsSheet";
import { UnlockSheet } from "./UnlockSheet";
import { WorkoutSheet } from "./WorkoutSheet";

const SHEETS = {
  add: AddSheet,
  enjoy: AddReward,
  review: ReviewSheet,
  settings: SettingsSheet,
  rewards: RewardsSheet,
  workout: WorkoutSheet,
  unlock: UnlockSheet,
  import: ImportSheet,
};

export function Sheets({ name }: { name: SheetName }) {
  const { edited } = useDesk();
  if (name === "deadline") return edited && <DeadlineSheet key={edited.id} due={edited} />;
  const S = SHEETS[name];
  return <S key={name} />;
}
