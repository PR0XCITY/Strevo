import { useCallback, useEffect, useRef, useState, type UIEvent } from "react";
import styles from "./App.module.css";
import {
  endFocus,
  loadView,
  readPhone,
  readStartup,
  pourTask,
  startFocus,
  takeAsk,
  takeCountQuestion,
  readUpdates,
  type BottleView,
  type DayView,
  type DueView,
  type FindView,
  type Level,
  type MealSlot,
  type Pick,
  type TaskForm,
  type TaskView,
  type View,
} from "./api";
import { Button } from "./components/Button";
import { IconButton } from "./components/IconButton";
import { FocusLayer } from "./components/FocusLayer";
import { TitleBar } from "./components/TitleBar";
import { showColour } from "./colour";
import { DeskContext, errorText, type Desk, type MealPlan, type SheetName } from "./desk";
import { Food } from "./screens/Food";
import { Inbox } from "./screens/Inbox";
import { Missed } from "./screens/Missed";
import { Parked } from "./screens/Parked";
import { Setup } from "./screens/Setup";
import { Shelf } from "./screens/Shelf";
import { Timetable } from "./screens/Timetable";
import { Today } from "./screens/Today";
import { Week } from "./screens/Week";
import { Workout } from "./screens/Workout";
import { Sheets } from "./sheets/Sheets";
import { TimeUpSheet } from "./sheets/TimeUpSheet";
import { useSync } from "./link";
import { PhoneFrame } from "./phone/PhoneFrame";
import { followAsks, isDesktop } from "./window";

const TABS = [
  { id: "today", name: "Today", Screen: Today },
  { id: "timetable", name: "Timetable", Screen: Timetable },
  { id: "workout", name: "Workout", Screen: Workout },
  { id: "food", name: "Food", Screen: Food },
  { id: "shelf", name: "Shelf", Screen: Shelf },
  { id: "missed", name: "Missed", Screen: Missed },
  { id: "parked", name: "Parked", Screen: Parked },
  { id: "inbox", name: "Inbox", Screen: Inbox },
];

const TOAST_MS = 6000;
const FRESH_MS = 1200;
const CLOCK_MS = 60000;

function ignore() {
  return null;
}

interface Toast {
  text: string;
  undo: (() => void) | null;
}

export function App() {
  const [view, setView] = useState<View | null>(null);
  const [error, setError] = useState("");
  const [tab, setTab] = useState("today");
  const [sheet, setSheet] = useState<SheetName | null>(null);
  const [edited, setEdited] = useState<DueView | null>(null);
  const [found, setFound] = useState<FindView | null>(null);
  const [bottle, setBottle] = useState<BottleView["tier"]>("day");
  const [exercise, setExercise] = useState("");
  const [meal, setMeal] = useState<MealPlan>({ slot: "breakfast", picks: [] });
  const [form, setForm] = useState<TaskForm | null>(null);
  const [formFrom, setFormFrom] = useState<SheetName | null>(null);
  const [held, setHeld] = useState<TaskView | null>(null);
  const [focused, setFocused] = useState<string | null>(null);
  const [toast, setToast] = useState<Toast | null>(null);
  const [motion, setMotion] = useState({ drops: 0, parties: 0, dropTask: "" });
  const [isScrolled, setScrolled] = useState(false);
  const [name, setName] = useState("");
  const [isFresh, setFresh] = useState(true);
  const latest = useRef<View | null>(null);
  const bubble = useRef<HTMLDivElement>(null);

  const accept = useCallback(function accept(v: View) {
    latest.current = v;
    setView(v);
    setError("");
  }, []);

  const refresh = useCallback(
    async function refresh() {
      const v = latest.current;
      const d = v && v.day.date !== v.today ? v.day.date : null;
      try {
        accept(await loadView(d));
      } catch (e) {
        if (!latest.current) setError(errorText(e));
      }
    },
    [accept],
  );

  useEffect(
    function followTheDay() {
      function refreshIfSeen() {
        if (!document.hidden) void refresh();
      }
      const first = setTimeout(refreshIfSeen, 0);
      const t = setInterval(refreshIfSeen, CLOCK_MS);
      window.addEventListener("focus", refreshIfSeen);
      return function stop() {
        clearTimeout(first);
        clearInterval(t);
        window.removeEventListener("focus", refreshIfSeen);
      };
    },
    [refresh],
  );

  const answerAsk = useCallback(
    async function answerAsk() {
      const a = await takeAsk();
      if (!a) return;
      const v = await loadView(null);
      if (!v.isReady) return;
      accept(v);
      setTab("today");
      if (a.kind === "add") {
        setSheet("add");
        return;
      }
      setSheet(null);
      setFocused(a.kind === "focus" ? a.task : null);
    },
    [accept],
  );

  const isLoaded = view !== null;

  const isReady = view?.isReady ?? false;

  useEffect(
    function readDevice() {
      async function read() {
        const s = await (isDesktop ? readStartup() : readPhone());
        if ("top" in s) document.documentElement.style.setProperty("--safe-top", `${s.top}px`);
        setName(s.name);
        showColour(s.colour);
      }
      read().catch(ignore);
    },
    [isReady],
  );

  useSync(refresh);

  useEffect(
    function followTray() {
      if (!isLoaded || !isDesktop) return;
      function look() {
        answerAsk().catch(ignore);
      }
      look();
      return followAsks(look);
    },
    [isLoaded, answerAsk],
  );

  useEffect(
    function lookForNews() {
      if (!isReady) return;
      async function look() {
        if (await takeCountQuestion()) {
          setSheet(showFirst);
          return;
        }
        if (!isDesktop) return;
        const { found } = await readUpdates();
        if (found) setToast({ text: `Strevo ${found} is out. You can install it in Settings.`, undo: null });
      }
      function showFirst(s: SheetName | null) {
        return s ?? "count";
      }
      look().catch(ignore);
    },
    [isReady],
  );

  useEffect(
    function settle() {
      if (!isLoaded) return;
      function stopStagger() {
        setFresh(false);
      }
      const t = setTimeout(stopStagger, FRESH_MS);
      return function stop() {
        clearTimeout(t);
      };
    },
    [isLoaded],
  );

  useEffect(
    function hideToast() {
      if (!toast) return;
      bubble.current?.showPopover();
      function clear() {
        setToast(null);
      }
      const t = setTimeout(clear, TOAST_MS);
      return function stop() {
        clearTimeout(t);
      };
    },
    [toast],
  );

  if (!view) {
    return (
      <div className={styles.app}>
        <TitleBar />
        <div className={styles.center}>
          {error ? (
            <>
              <p role="alert">{error}</p>
              <Button kind="main" onClick={refresh}>
                Try again
              </Button>
            </>
          ) : (
            <p className={styles.late}>Opening your day</p>
          )}
        </div>
      </div>
    );
  }

  const day = view.day;

  function say(text: string, undo?: () => void) {
    function takeBack() {
      setToast(null);
      undo?.();
    }
    setToast({ text, undo: undo ? takeBack : null });
  }

  async function act(p: Promise<View>) {
    try {
      accept(await p);
      return true;
    } catch (e) {
      say(errorText(e));
      return false;
    }
  }

  function splash(before: DayView, dropTask: string) {
    const now = latest.current?.day;
    if (!now || now.date !== before.date) return;
    const drop = now.poured > before.poured ? 1 : 0;
    const party = now.isFull && !before.isFull ? 1 : 0;
    setMotion(function bump(m) {
      return { drops: m.drops + drop, parties: m.parties + party, dropTask };
    });
  }

  async function pour(t: TaskView, value: TaskView["value"]) {
    const before = day;
    if (!(await act(pourTask(day.date, t.id, value)))) return;
    splash(before, t.id);
    function undo() {
      void act(pourTask(before.date, t.id, t.value));
    }
    const w = value === 1 ? "Poured" : value === 0.5 ? "Half" : "Taken back";
    say(`${w}: ${t.name}`, undo);
  }

  function focusOn(t: TaskView) {
    setToast(null);
    setFocused(t.id);
  }

  function quitFocus() {
    setFocused(null);
  }

  async function beginFocus(minutes: number, level: Level | null) {
    if (focused && (await act(startFocus(focused, minutes, level)))) setFocused(null);
  }

  async function finishFocus(result: "full" | "half" | "left") {
    const f = view?.focus;
    if (!f) return;
    const before = day;
    if (!(await act(endFocus(f.id, result))) || result === "left") return;
    splash(before, f.task);
    function undo() {
      if (f) void act(pourTask(f.date, f.task, 0));
    }
    say(`${result === "full" ? "Poured" : "Half"}: ${f.name}`, undo);
  }

  function editDue(d: DueView) {
    setEdited(d);
    setSheet("deadline");
  }

  function openFind(f: FindView, s: "find" | "link") {
    setFound(f);
    setSheet(s);
  }

  function openWishes(t: BottleView["tier"]) {
    setBottle(t);
    setSheet("wishes");
  }

  function addWish(t: BottleView["tier"]) {
    setBottle(t);
    setSheet("reward");
  }

  function openExercise(id: string) {
    setExercise(id);
    setSheet("exercise");
  }

  function openMeal(slot: MealSlot, picks: Pick[]) {
    setMeal({ slot, picks });
    setSheet("meal");
  }

  function editTask(f: TaskForm, from: SheetName | null) {
    setForm(f);
    setFormFrom(from);
    setSheet("task");
  }

  function hold(t: TaskView) {
    setHeld(t);
    setSheet("actions");
  }

  function removeTask(f: TaskForm) {
    setForm(f);
    setSheet("remove");
  }

  function show(date: string) {
    setMotion({ drops: 0, parties: 0, dropTask: "" });
    void act(loadView(date));
  }

  function goTo(id: string) {
    setMotion({ drops: 0, parties: 0, dropTask: "" });
    setToast(null);
    setScrolled(false);
    setTab(id);
  }

  function watchScroll(e: UIEvent<HTMLElement>) {
    setScrolled(e.currentTarget.scrollTop > 0);
  }

  function goBack() {
    show(day.previous);
  }

  function goOn() {
    show(day.next);
  }

  function goToday() {
    if (view) show(view.today);
  }

  function openAdd() {
    setSheet("add");
  }

  function openSettings() {
    setSheet("settings");
  }

  function close() {
    setSheet(null);
  }

  const desk: Desk = {
    view,
    name,
    ...motion,
    isFresh,
    act,
    pour,
    show,
    open: setSheet,
    close,
    say,
    edited,
    editDue,
    found,
    openFind,
    focusOn,
    bottle,
    openWishes,
    addWish,
    exercise,
    openExercise,
    meal,
    openMeal,
    held,
    hold,
    form,
    formFrom,
    editTask,
    removeTask,
  };

  function renderTab(t: (typeof TABS)[number]) {
    function pick() {
      goTo(t.id);
    }
    return (
      <button
        key={t.id}
        className={styles.tab}
        aria-current={t.id === tab ? "page" : undefined}
        onClick={pick}
      >
        {t.id === "timetable" && view?.kinds ? "Week" : t.name}{" "}
        {t.id === "inbox" && finds > 0 && <span className={styles.count}>{finds}</span>}
      </button>
    );
  }

  const { isShown, finds: { length: finds } } = view.inbox;

  function isListed(t: (typeof TABS)[number]) {
    if (t.id === "food") return view?.food != null;
    return t.id !== "inbox" || isShown || tab === "inbox";
  }

  function isCurrent(t: (typeof TABS)[number]) {
    return t.id === tab;
  }

  function isFocused(t: TaskView) {
    return t.id === focused;
  }

  const picked = day.tasks.find(isFocused);

  const Screen =
    tab === "timetable" && view.kinds ? Week : (TABS.filter(isListed).find(isCurrent)?.Screen ?? Today);

  return (
    <DeskContext value={desk}>
      {!view.isReady ? (
        <Setup />
      ) : isDesktop ? (
        <div className={styles.app}>
          <TitleBar className={`${styles.header} ${isScrolled ? styles.scrolled : ""}`}>
            <span className={styles.brand}>Strevo</span>
            <nav className={styles.nav} aria-label="Screens">
              {TABS.filter(isListed).map(renderTab)}
            </nav>
            <span className={styles.date}>
              <IconButton icon="left" label="Previous day" onClick={goBack} />
              <button
                className={styles.dateLabel}
                onClick={goToday}
                aria-label={`${day.label}, go to today`}
                title="Go to today"
              >
                {day.label}
              </button>
              <IconButton icon="right" label="Next day" onClick={goOn} />
            </span>
            <IconButton icon="add" label="Add" isTinted onClick={openAdd} />
            <IconButton icon="settings" label="Settings" onClick={openSettings} />
          </TitleBar>
          <main key={tab} className={styles.body} onScroll={watchScroll}>
            <div className={styles.column}>
              <Screen />
            </div>
          </main>
        </div>
      ) : (
        <PhoneFrame tab={tab} goTo={goTo} />
      )}
      {sheet && <Sheets name={sheet} />}
      {(view.focus || picked?.focus) && (
        <FocusLayer
          name={picked?.name ?? ""}
          plan={picked?.focus ?? null}
          focus={view.focus}
          onStart={beginFocus}
          onQuit={quitFocus}
          onEnd={finishFocus}
        />
      )}
      {view.timer && <TimeUpSheet key={view.timer.ends} timer={view.timer} />}
      {toast && (
        <div ref={bubble} popover="manual" className={styles.toast} role="status">
          <span className={styles.toastText}>{toast.text}</span>
          {toast.undo && (
            <button className={styles.undo} onClick={toast.undo}>
              Undo
            </button>
          )}
        </div>
      )}
    </DeskContext>
  );
}
