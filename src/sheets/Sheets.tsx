import { useDesk, type SheetName } from "../desk";
import { AddReward, AddSheet } from "./AddSheet";
import { ClaudeSheet } from "./ClaudeSheet";
import { CountSheet } from "./CountSheet";
import { DeadlineSheet } from "./DeadlineSheet";
import { EnjoySheet } from "./EnjoySheet";
import { EraseSheet } from "./EraseSheet";
import { ExerciseSheet } from "./ExerciseSheet";
import { FeedbackSheet } from "./FeedbackSheet";
import { FindSheet, LinkSheet } from "./FindSheet";
import { FoodFileSheet } from "./FoodFileSheet";
import { FoodFoundSheet } from "./FoodFoundSheet";
import { FoodsSheet } from "./FoodsSheet";
import { GymSheet } from "./GymSheet";
import { HabitsSheet } from "./HabitsSheet";
import { ImportSheet, MadeSheet } from "./ImportSheet";
import { LicencesSheet } from "./LicencesSheet";
import { MealSheet } from "./MealSheet";
import { PackSheet } from "./PackSheet";
import { PairSheet } from "./PairSheet";
import { RemoveSheet } from "./RemoveSheet";
import { ReviewSheet } from "./ReviewSheet";
import { RunsSheet } from "./RunsSheet";
import { SettingsSheet } from "./SettingsSheet";
import { SuggestionSheet } from "./SuggestionSheet";
import { TargetsSheet } from "./TargetsSheet";
import { TaskActions } from "./TaskActions";
import { TaskSheet } from "./TaskSheet";
import { UnlockSheet } from "./UnlockSheet";
import { LeaveSheet, WeekSheet } from "./WeekSheet";
import { WeightSheet } from "./WeightSheet";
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
  made: MadeSheet,
  pack: PackSheet,
  week: WeekSheet,
  leave: LeaveSheet,
  habits: HabitsSheet,
  pair: PairSheet,
  actions: TaskActions,
  runs: RunsSheet,
  claude: ClaudeSheet,
  suggestion: SuggestionSheet,
  weight: WeightSheet,
  gym: GymSheet,
  count: CountSheet,
  feedback: FeedbackSheet,
  licences: LicencesSheet,
  erase: EraseSheet,
  meal: MealSheet,
  foods: FoodsSheet,
  targets: TargetsSheet,
  foodfile: FoodFileSheet,
  foodfound: FoodFoundSheet,
};

export function Sheets({ name }: { name: SheetName }) {
  const { edited, found, form, formFrom, bottle, exercise, open, close } = useDesk();
  function leaveForm() {
    if (formFrom) open(formFrom);
    else close();
  }
  if (name === "exercise") return <ExerciseSheet key={exercise} id={exercise} />;
  if (name === "wishes") return <WishesSheet key={bottle} tier={bottle} />;
  if (name === "task") return form && <TaskSheet key={form.key} form={form} onDone={leaveForm} />;
  if (name === "remove") return form && <RemoveSheet form={form} />;
  if (name === "deadline") return edited && <DeadlineSheet key={edited.id} due={edited} />;
  if (name === "find") return found && <FindSheet key={found.id} find={found} />;
  if (name === "link") return found && <LinkSheet find={found} />;
  const S = SHEETS[name];
  return <S key={name} />;
}
