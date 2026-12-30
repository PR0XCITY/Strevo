import { invoke } from "@tauri-apps/api/core";

export type Weekday = "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";
export type Pour = 0 | 0.5 | 1;
export type DayKind = "busy" | "free" | "light";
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

export type Level = "easy" | "medium" | "hard";

export interface FocusOption {
  name: string;
  detail: string;
  minutes: number;
  level: Level | null;
}

export interface FocusPlan {
  ask: string;
  minutes: number;
  least: number;
  most: number;
  step: number;
  options: FocusOption[];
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
  focus: FocusPlan | null;
}

export interface DueView {
  id: string;
  name: string;
  when: string;
  left: string;
  logged: string;
  short: string | null;
  tone: "calm" | "near" | "late";
  kind: string;
  title: string;
  due: string;
  minutes: number;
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
  dropLine: string | null;
  due: DueView[];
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
  isOpen: boolean;
  isTimed: boolean;
  ends: number | null;
}

export interface FocusView {
  id: string;
  date: string;
  task: string;
  name: string;
  doneLabel: string;
  started: number;
  halfAt: number;
  ends: number;
}

export interface TimerView {
  tier: string;
  period: string;
  name: string;
  ends: number;
}

export interface ReviewView {
  isDue: boolean;
  line: string;
  skipped: string;
  why: string | null;
  whys: { name: string; fix: string }[];
}

export interface DeadlineDraft {
  id: string | null;
  kind: string;
  name: string;
  due: string;
  minutes: number;
}

export interface VerdictView {
  fit: "fits" | "moves" | "short";
  title: string;
  detail: string;
  already: string | null;
}

export interface RewardNames {
  day: string;
  day_home: string;
  week: string;
  month: string;
}

export interface TaskForm {
  key: string;
  title: string;
  name: string;
  tail: string;
  detail: string;
  writesDetail: boolean;
  ml: number;
  minutes: number;
  removal: string;
}

export interface TaskEdit {
  name: string | null;
  detail: string | null;
  ml: number | null;
  minutes: number | null;
}

export type TaskState = "on" | "off" | "removed";

export interface TaskMenu {
  canSkip: boolean;
  form: TaskForm | null;
}

export interface SkippedView {
  id: string;
  name: string;
}

export interface HabitView {
  name: string;
  detail: string;
  isOn: boolean;
  form: TaskForm;
}

export interface PlanView {
  menus: Record<string, TaskMenu>;
  skipped: SkippedView[];
  skipNote: string | null;
  canBringBack: boolean;
  habits: HabitView[];
  removed: HabitView[];
}

export interface WishDraft {
  id: string | null;
  tier: BottleView["tier"];
  name: string;
  place: "any" | "away" | "home";
  timer_minutes: number | null;
  once: boolean;
}

export interface WishView {
  id: string;
  name: string;
  detail: string;
  place: WishDraft["place"];
  timerMinutes: number | null;
  once: boolean;
  picked: string | null;
  isHeld: boolean;
}

export interface EnjoyedView {
  id: string;
  name: string;
  date: string;
}

export interface WishList {
  tier: BottleView["tier"];
  title: string;
  isEmpty: boolean;
  lockNote: string | null;
  wishes: WishView[];
  enjoyed: EnjoyedView[];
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

export type MealSlot = "breakfast" | "lunch" | "snack" | "dinner" | "night";

export interface Pick {
  key: string;
  qty: number;
}

export interface FoodItemView extends Pick {
  name: string;
  unit: string;
  step: number;
}

export interface SlotView {
  slot: MealSlot;
  name: string;
  detail: string;
  isFull: boolean;
  energy: string | null;
  usual: Pick[] | null;
  items: FoodItemView[];
}

export interface MealIdea {
  id: string;
  name: string;
  slot: MealSlot;
  reason: string;
  foods: string;
  numbers: string;
  picks: Pick[];
}

export interface SumView {
  name: string;
  now: string;
  of: string;
  percent: number;
}

export interface FoodChip {
  name: string;
  picks: Pick[];
}

export interface FoodDraft {
  id: string | null;
  name: string;
  unit: string;
  step: number;
  kcal: number;
  protein: number;
  fat: number;
  carb: number;
  fibre: number;
  tags: string[];
}

export interface FoodRow extends FoodDraft {
  id: string;
  aka: string[];
  had: boolean;
  isEstimate: boolean;
  line: string;
}

export interface MealRow {
  id: string;
  name: string;
  slot: MealSlot;
  line: string;
  picks: Pick[];
}

export type FoodPlace = "college" | "home";

export interface FoodTarget {
  kcal: number;
  least?: number;
  protein: number;
  proteinTop?: number;
  fat?: number;
  fibre?: number;
}

export interface FoodChange {
  group: string;
  name: string;
  kind: "new" | "changed" | "removed";
  detail: string;
  parts: { label: string; old: string; new: string }[];
}

export interface FoodFound {
  id: string;
  title: string;
  changes: FoodChange[];
  problem: string | null;
  more: number;
}

export interface FoodView {
  isEmpty: boolean;
  isOpen: boolean;
  title: string;
  line: string;
  slots: SlotView[];
  next: MealSlot | null;
  heading: string;
  ideas: MealIdea[];
  quiet: string | null;
  sumsTitle: string;
  sums: SumView[];
  floor: string | null;
  offer: { line: string; idea: MealIdea | null } | null;
  chips: FoodChip[];
  foods: FoodRow[];
  meals: MealRow[];
  targets: {
    isHome: boolean;
    place: string;
    college: FoodTarget | null;
    home: FoodTarget | null;
    leastKcal: number;
  };
  note: string;
  found: FoodFound | null;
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
  streakLine: string;
  focus: FocusView | null;
  timer: TimerView | null;
  review: ReviewView;
  deadlineForm: { kinds: string[]; hint: string; first: string; due: string };
  workout: WorkoutView | null;
  shelf: BottleView[];
  rewards: Partial<RewardNames>;
  atHome: boolean;
  enjoy: string[];
  ideas: IdeaView[];
  ideasLine: string;
  added: AddedItem[];
  plan: PlanView;
  ahead: string | null;
  hasPlaces: boolean;
  wishes: WishList[];
  inbox: { isShown: boolean; finds: FindView[] };
  suggestion: SuggestionView | null;
  weight: WeightView;
  gym: GymView;
  setup: SetupView;
  kinds: KindsView | null;
  food: FoodView | null;
}

export interface WeekDraft {
  habits: string[];
  busy: Weekday[];
  freeFrom: string;
}

export interface SetupView extends WeekDraft {
  needsHabits: boolean;
  hasFileHabits: boolean;
  hasLock: boolean;
  line: string;
  choices: string[];
  times: string[];
}

export interface KindDay {
  date: string;
  kind: DayKind;
  amount: string;
  session: string;
  canChange: boolean;
}

export interface KindsView {
  kind: DayKind;
  line: string;
  canChange: boolean;
  week: KindDay[];
}

export interface SectionLine {
  when: string;
  what: string;
}

export interface Section {
  title: string;
  lines: SectionLine[];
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
  dates: Section[];
  isPack: boolean;
  hasHabits: boolean;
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

export interface Startup {
  isOn: boolean;
  isMuted: boolean;
  minutes: number;
  choices: number[];
  name: string;
  colour: Colour;
}

export interface Phone {
  name: string;
  colour: Colour;
  reminder: string;
  choices: string[];
  isMuted: boolean;
  top: number;
}

export interface FindView {
  id: string;
  label: string;
  title: string;
  detail: string;
  by: string;
  link: string | null;
  isIdea: boolean;
  kind: string;
  due: string;
  minutes: number;
}

export interface SuggestedDay {
  short: string;
  before: string;
  beforeDetail: string;
  after: string;
  afterDetail: string;
  beforeExercises: string[];
  afterExercises: string[];
  isChanged: boolean;
}

export interface ChartPoint {
  x: number;
  y: number;
  label: string;
  text: string;
}

export interface ChartView {
  points: ChartPoint[];
  goal: [number, number][];
}

export interface WeightEntry {
  date: string;
  label: string;
  kg: number;
  text: string;
}

export interface WeightView {
  now: string | null;
  goal: string | null;
  quiet: string | null;
  pace: string | null;
  chart: ChartView | null;
  entries: WeightEntry[];
  first: string;
}

export interface GymDay {
  label: string;
  text: string;
}

export interface SetView {
  id: string;
  kg: number;
  reps: number;
  text: string;
}

export interface ExerciseView {
  id: string;
  name: string;
  line: string;
  plan: string | null;
  last: GymDay | null;
  sets: SetView[];
  nextKg: number | null;
  nextReps: number | null;
  history: GymDay[];
}

export interface GymView {
  isLocked: boolean;
  isOpen: boolean;
  note: string | null;
  day: string;
  exercises: ExerciseView[];
}

export interface SetDraft {
  id: string | null;
  date: string;
  exercise: string;
  kg: number;
  reps: number;
}

export interface SuggestionView {
  id: string;
  more: number;
  rows: SuggestedDay[];
}

export interface ConnectionsView {
  leetcode: { username: string | null; line: string };
  inbox?: { folder: string | null; line: string };
  claude?: { isOn: boolean; config: string; file: string | null };
}

export interface LinkView {
  line: string;
  devices: { device: string; name: string; line: string }[];
  problem: string | null;
  offer: { size: number; cells: boolean[]; seconds: number } | null;
  guest: { name: string; code: string } | null;
  code: string | null;
}

export type Colour = "amber" | "sage" | "blue" | "rose";

export type Ask = { kind: "add" } | { kind: "today" } | { kind: "focus"; task: string };

export interface Glance {
  isReady: boolean;
  poured: number;
  total: number;
  isFull: boolean;
  lines: { name: string; due: string | null }[];
  more: number;
  colour: Colour;
  inbox: string | null;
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

export function skipTask(date: string, task: string) {
  return invoke<View>("skip_task", { date, task });
}

export function bringBackTask(date: string, task: string) {
  return invoke<View>("bring_back_task", { date, task });
}

export function editTask(date: string, key: string, edit: TaskEdit) {
  return invoke<View>("edit_task", { date, key, edit });
}

export function setTaskState(date: string, key: string, state: TaskState) {
  return invoke<View>("set_task_state", { date, key, state });
}

export function setKind(date: string, kind: DayKind) {
  return invoke<View>("set_kind", { date, kind });
}

export function saveWeek(date: string, week: WeekDraft) {
  return invoke<View>("save_week", { date, week });
}

export function removeTimetable(date: string, week: WeekDraft) {
  return invoke<View>("remove_timetable", { date, week });
}

export function putBackTimetable(date: string) {
  return invoke<View>("put_back_timetable", { date });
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

export function saveWish(date: string, draft: WishDraft) {
  return invoke<View>("save_wish", { date, draft });
}

export function deleteWish(date: string, id: string) {
  return invoke<View>("delete_wish", { date, id });
}

export function moveWish(date: string, id: string, up: boolean) {
  return invoke<View>("move_wish", { date, id, up });
}

export function pickWish(date: string, id: string) {
  return invoke<View>("pick_wish", { date, id });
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

export function saveWeight(date: string, on: string, kg: number) {
  return invoke<View>("save_weight", { date, on, kg });
}

export function deleteWeight(date: string, on: string) {
  return invoke<View>("delete_weight", { date, on });
}

export function addExercise(date: string, name: string) {
  return invoke<View>("add_exercise", { date, name });
}

export function renameExercise(date: string, id: string, name: string) {
  return invoke<View>("rename_exercise", { date, id, name });
}

export function moveExercise(date: string, id: string, up: boolean) {
  return invoke<View>("move_exercise", { date, id, up });
}

export function removeExercise(date: string, id: string) {
  return invoke<View>("remove_exercise", { date, id });
}

export function saveSet(date: string, draft: SetDraft) {
  return invoke<View>("save_set", { date, draft });
}

export function deleteSet(date: string, id: string) {
  return invoke<View>("delete_set", { date, id });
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

export function showPack() {
  return invoke<Section[]>("show_pack");
}

export function exportPack() {
  return invoke<string | null>("export_pack");
}

export function readRequest() {
  return invoke<string>("read_request");
}

export function backUpNow() {
  return invoke<DataStatus>("back_up_now");
}

export function readDataStatus() {
  return invoke<DataStatus>("data_status");
}

export function judgeDeadline(draft: DeadlineDraft) {
  return invoke<VerdictView>("judge_deadline", { draft });
}

export function saveDeadline(date: string, draft: DeadlineDraft) {
  return invoke<View>("save_deadline", { date, draft });
}

export function closeDeadline(date: string, id: string, done: boolean) {
  return invoke<View>("close_deadline", { date, id, done });
}

export function deleteDeadline(date: string, id: string) {
  return invoke<View>("delete_deadline", { date, id });
}

export function startFocus(task: string, minutes: number, level: Level | null) {
  return invoke<View>("start_focus", { task, minutes, level });
}

export function endFocus(id: string, result: "full" | "half" | "left") {
  return invoke<View>("end_focus", { id, result });
}

export function claimReward(date: string, tier: BottleView["tier"]) {
  return invoke<View>("claim_reward", { date, tier });
}

export function endReward(date: string, tier: string, period: string) {
  return invoke<View>("end_reward", { date, tier, period });
}

export function saveReview(date: string, why: string) {
  return invoke<View>("save_review", { date, why });
}

export function readStartup() {
  return invoke<Startup>("read_startup");
}

export function setStartup(on: boolean) {
  return invoke<Startup>("set_startup", { on });
}

export function setColour(colour: Colour) {
  return invoke<Startup>("set_startup", { colour });
}

export function setNudgeMinutes(minutes: number) {
  return invoke<Startup>("set_nudge_minutes", { minutes });
}

export function openNotificationSettings() {
  return invoke<null>("open_notification_settings");
}

export function takeAsk() {
  return invoke<Ask | null>("take_ask");
}

export function loadPanel() {
  return invoke<Glance>("load_panel");
}

export function popupReady(height: number) {
  return invoke<null>("popup_ready", { height });
}

export function openMain() {
  return invoke<null>("open_main");
}

export function readLink() {
  return invoke<LinkView>("read_link");
}

export function removeDevice(device: string) {
  return invoke<LinkView>("remove_device", { device });
}

export function offerPairing() {
  return invoke<LinkView>("offer_pairing");
}

export function cancelPairing() {
  return invoke<LinkView>("cancel_pairing");
}

export function answerPairing(yes: boolean) {
  return invoke<LinkView>("answer_pairing", { yes });
}

export function askNetwork() {
  return invoke<boolean>("ask_network");
}

export function readFrame(width: number, height: number, grey: string) {
  return invoke<string | null>("read_frame", { width, height, grey });
}

export interface MealVerdict {
  total: string;
  hint: string | null;
}

export function weighMeal(date: string, slot: MealSlot, items: Pick[]) {
  return invoke<MealVerdict>("weigh_meal", { date, slot, items });
}

export function saveFoodLog(date: string, slot: MealSlot, items: Pick[]) {
  return invoke<View>("save_food_log", { date, slot, items });
}

export function saveMeal(date: string, name: string, slot: MealSlot, items: Pick[]) {
  return invoke<View>("save_meal", { date, name, slot, items });
}

export function removeMeal(date: string, id: string) {
  return invoke<View>("remove_meal", { date, id });
}

export function saveFood(date: string, draft: FoodDraft) {
  return invoke<View>("save_food", { date, draft });
}

export function removeFood(date: string, id: string) {
  return invoke<View>("remove_food", { date, id });
}

export function saveTarget(date: string, place: FoodPlace, target: FoodTarget) {
  return invoke<View>("save_target", { date, place, target });
}

export function setFood(date: string, on: boolean) {
  return invoke<View>("set_food", { date, on });
}

export function setFoodPlace(date: string, home: boolean) {
  return invoke<View>("set_food_place", { date, home });
}

export function answerFood(date: string, id: string, accept: boolean) {
  return invoke<View>("answer_food", { date, id, accept });
}

export function undoFood(date: string) {
  return invoke<View>("undo_food", { date });
}

export function checkFoodText(text: string) {
  return invoke<{ changes: FoodChange[] }>("check_food_text", { text });
}

export function pickFoodFile() {
  return invoke<{ changes: FoodChange[] } | null>("pick_food_file");
}

export function applyFood(date: string) {
  return invoke<View>("apply_food", { date });
}

export function readFoodText(days: number) {
  return invoke<string>("read_food_text", { days });
}

export function exportFoodText(days: number) {
  return invoke<string | null>("export_food_text", { days });
}

export function readFoodFormat() {
  return invoke<string>("read_food_format");
}

export function joinCode(code: string) {
  return invoke<LinkView>("join_code", { code });
}

export function syncNow() {
  return invoke<null>("sync_now");
}

export function setAddress(address: string) {
  return invoke<LinkView>("set_address", { address });
}

export function readPhone() {
  return invoke<Phone>("read_phone");
}

export function setPhone(change: { colour?: Colour; reminder?: string }) {
  return invoke<Phone>("set_phone", change);
}

export function askNotifications() {
  return invoke<Phone>("ask_notifications");
}

export function leaveApp() {
  return invoke<null>("leave_app");
}

export function readConnections() {
  return invoke<ConnectionsView>("read_connections");
}

export function setLeetcode(username: string | null) {
  return invoke<ConnectionsView>("set_leetcode", { username });
}

export function setClaude(on: boolean) {
  return invoke<ConnectionsView>("set_claude", { on });
}

export function pickInbox() {
  return invoke<ConnectionsView>("pick_inbox");
}

export function stopInbox() {
  return invoke<ConnectionsView>("stop_inbox");
}

export function addFind(date: string, id: string, draft: DeadlineDraft) {
  return invoke<View>("add_find", { date, id, draft });
}

export function parkFind(date: string, id: string) {
  return invoke<View>("park_find", { date, id });
}

export function hideFind(date: string, id: string) {
  return invoke<View>("hide_find", { date, id });
}

export function openFindLink(id: string) {
  return invoke<null>("open_find_link", { id });
}

export function answerProposal(date: string, id: string, accept: boolean) {
  return invoke<View>("answer_proposal", { date, id, accept });
}

export interface UpdateState {
  found: string | null;
  isWeekly: boolean;
}

export interface CountState {
  isOn: boolean;
  message: string;
}

export type Page = "feedback" | "downloads" | "privacy";

export function readUpdates() {
  return invoke<UpdateState>("read_updates");
}

export function setWeeklyCheck(on: boolean) {
  return invoke<UpdateState>("set_weekly_check", { on });
}

export function checkUpdates() {
  return invoke<UpdateState>("check_updates");
}

export function installUpdate() {
  return invoke<UpdateState>("install_update");
}

export function readCount() {
  return invoke<CountState | null>("read_count");
}

export function setCount(on: boolean) {
  return invoke<CountState | null>("set_count", { on });
}

export function takeCountQuestion() {
  return invoke<boolean>("take_count_question");
}

export function openPage(page: Page) {
  return invoke<null>("open_page", { page });
}

export function readDetails() {
  return invoke<string>("read_details");
}

export function eraseEverything() {
  return invoke<View>("erase_everything");
}
