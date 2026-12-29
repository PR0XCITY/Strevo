import { invoke } from "@tauri-apps/api/core";

export type Weekday = "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";
export type Pour = 0 | 0.5 | 1;
export type When = "every_day" | "work_days" | "free_days" | "just_this_day";

export interface ClassSlot {
  start: string;
  end: string;
  course: string;
  room: string;
  isOff: boolean;
}

export interface ExamSlot {
  exam: string;
  slot: string;
  name: string;
  hasPaper: boolean;
}

export interface TaskView {
  id: string;
  name: string;
  detail: string;
  cost: string;
  ml: number;
  value: Pour;
  status: string;
  isNew: boolean;
}

export interface DayView {
  date: string;
  label: string;
  weekday: string;
  previous: string;
  next: string;
  isOpen: boolean;
  note: string;
  reminder: string | null;
  free: string;
  headline: string;
  isOff: boolean;
  canClear: boolean;
  runsAs: Weekday | null;
  exam: ExamSlot | null;
  classes: ClassSlot[];
  tasks: TaskView[];
  poured: number;
  total: number;
  percent: number;
  isFull: boolean;
  newLine: string | null;
  cost: string;
  nextTask: { id: string; label: string } | null;
  rewardLine: string;
}

export interface WeekDay {
  date: string;
  name: string;
  short: string;
  isPicked: boolean;
  note: string;
  isOff: boolean;
  canClear: boolean;
  exam: ExamSlot | null;
  classes: ClassSlot[];
  percent: number;
}

export interface MonthDay {
  date: string;
  label: string;
  number: number;
  tag: string;
  kind: "free" | "classes" | "paper" | "lab";
  isPicked: boolean;
  isChanged: boolean;
}

export interface MonthView {
  name: string;
  pad: number;
  days: MonthDay[];
}

export interface YearDay {
  label: string;
  percent: number;
  mark: "none" | "paper" | "deadline";
  isPicked: boolean;
}

export interface YearView {
  title: string;
  pad: number;
  months: { name: string; column: number }[];
  days: YearDay[];
}

export interface GoalView {
  name: string;
  value: string;
}

export interface SessionView {
  date: string;
  weekday: Weekday;
  short: string;
  name: string;
  detail: string;
  planName: string;
  planDetail: string;
  value: Pour;
  isRest: boolean;
  isOpen: boolean;
  isPicked: boolean;
}

export interface WorkoutView {
  title: string;
  isLocked: boolean;
  lockNote: string;
  avoid: string[];
  sessions: SessionView[];
  target: { title: string; from: string; to: string; left: string } | null;
}

export interface BottleView {
  tier: "day" | "week" | "month";
  name: string;
  when: string;
  percent: number;
  isFull: boolean;
}

export interface RewardNames {
  day: string;
  day_home: string;
  week: string;
  month: string;
}

export interface IdeaView {
  id: string;
  name: string;
  detail: string;
}

export interface AddedItem {
  id: string;
  kind: "task" | "goal";
  name: string;
  detail: string;
}

export interface View {
  today: string;
  isReady: boolean;
  hasProfile: boolean;
  semester: string;
  day: DayView;
  weekTitle: string;
  previousWeek: string;
  nextWeek: string;
  week: WeekDay[];
  months: MonthView[];
  labLabel: string;
  year: YearView;
  goals: GoalView[];
  streak: number;
  workout: WorkoutView | null;
  shelf: BottleView[];
  rewards: Partial<RewardNames>;
  atHome: boolean;
  enjoy: string[];
  ideas: IdeaView[];
  ideasLine: string;
  added: AddedItem[];
}

export interface SeriesLine {
  id: string;
  name: string;
  done: number;
  total: number;
}

export interface ProfilePreview {
  kind: "profile";
  semester: string;
  days: { name: string; courses: string; free: string }[];
  series: SeriesLine[];
  enjoy: string[];
  rewards: Partial<RewardNames>;
}

export interface ExportPreview {
  kind: "export";
  made: string;
  logs: number;
}

export type Preview = ProfilePreview | ExportPreview;

export interface DataStatus {
  version: string;
  folder: string;
  lastBackup: string | null;
}

export interface WorkoutPlan {
  weekday: Weekday;
  name: string;
  detail: string;
}

export function loadView(date: string | null) {
  return invoke<View>("load_view", { date });
}

export function pourTask(date: string, task: string, value: Pour) {
  return invoke<View>("pour_task", { date, task, value });
}

export function toggleHoliday(date: string) {
  return invoke<View>("toggle_holiday", { date });
}

export function runDayAs(date: string, weekday: Weekday | null) {
  return invoke<View>("run_day_as", { date, weekday });
}

export function toggleClass(date: string, start: string, course: string) {
  return invoke<View>("toggle_class", { date, start, course });
}

export function togglePaper(date: string) {
  return invoke<View>("toggle_paper", { date });
}

export function addTask(date: string, name: string, when: When, ml: number) {
  return invoke<View>("add_task", { date, name, when, ml });
}

export function addGoal(date: string, name: string) {
  return invoke<View>("add_goal", { date, name });
}

export function removeAdded(date: string, kind: AddedItem["kind"], id: string) {
  return invoke<View>("remove_added", { date, kind, id });
}

export function addIdea(date: string, name: string) {
  return invoke<View>("add_idea", { date, name });
}

export function dropIdea(date: string, id: string) {
  return invoke<View>("drop_idea", { date, id });
}

export function setEnjoy(date: string, items: string[]) {
  return invoke<View>("set_enjoy", { date, items });
}

export function setRewards(date: string, rewards: RewardNames) {
  return invoke<View>("set_rewards", { date, rewards });
}

export function setAtHome(date: string, on: boolean) {
  return invoke<View>("set_at_home", { date, on });
}

export function setWeightsOpen(date: string, on: boolean) {
  return invoke<View>("set_weights_open", { date, on });
}

export function setWorkoutWeek(date: string, week: WorkoutPlan[]) {
  return invoke<View>("set_workout_week", { date, week });
}

export function finishSetup() {
  return invoke<View>("finish_setup");
}

export function pickFile() {
  return invoke<Preview | null>("pick_file");
}

export function importFile(date: string | null, parts: Record<string, number>) {
  return invoke<View>("import_file", { date, parts });
}

export function exportFile() {
  return invoke<string | null>("export_file");
}

export function backUpNow() {
  return invoke<DataStatus>("back_up_now");
}

export function readDataStatus() {
  return invoke<DataStatus>("data_status");
}
