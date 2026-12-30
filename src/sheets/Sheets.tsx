import { useDesk, type SheetName } from "../desk";
import { AddReward, AddSheet } from "./AddSheet";
import { ClaudeSheet } from "./ClaudeSheet";
import { DeadlineSheet } from "./DeadlineSheet";
import { EnjoySheet } from "./EnjoySheet";
import { FindSheet, LinkSheet } from "./FindSheet";
import { HabitsSheet } from "./HabitsSheet";
import { ImportSheet } from "./ImportSheet";
import { PairSheet } from "./PairSheet";
import { RemoveSheet } from "./RemoveSheet";
import { ReviewSheet } from "./ReviewSheet";
import { RunsSheet } from "./RunsSheet";
import { SettingsSheet } from "./SettingsSheet";
import { SuggestionSheet } from "./SuggestionSheet";
import { TaskActions } from "./TaskActions";
import { TaskSheet } from "./TaskSheet";
import { UnlockSheet } from "./UnlockSheet";
import { WishesSheet } from "./WishesSheet";
import { WorkoutSheet } from "./WorkoutSheet";

const SHEETS = {
  add: AddSheet,
  reward: AddReward,
  enjoy: EnjoySheet,
  review: ReviewSheet,
  settings: SettingsSheet,
  workout: WorkoutSheet,
  unlock: UnlockSheet,
  import: ImportSheet,
  habits: HabitsSheet,
  pair: PairSheet,
  actions: TaskActions,
  runs: RunsSheet,
  claude: ClaudeSheet,
  suggestion: SuggestionSheet,
};

export function Sheets({ name }: { name: SheetName }) {
  const { edited, found, form, formFrom, bottle, open, close } = useDesk();
  function leaveForm() {
    if (formFrom) open(formFrom);
    else close();
  }
  if (name === "wishes") return <WishesSheet key={bottle} tier={bottle} />;
  if (name === "task") return form && <TaskSheet key={form.key} form={form} onDone={leaveForm} />;
  if (name === "remove") return form && <RemoveSheet form={form} />;
  if (name === "deadline") return edited && <DeadlineSheet key={edited.id} due={edited} />;
  if (name === "find") return found && <FindSheet key={found.id} find={found} />;
  if (name === "link") return found && <LinkSheet find={found} />;
  const S = SHEETS[name];
  return <S key={name} />;
}
