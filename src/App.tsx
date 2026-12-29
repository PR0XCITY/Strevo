import { useCallback, useEffect, useRef, useState } from "react";
import styles from "./App.module.css";
import { loadView, pourTask, type TaskView, type View } from "./api";
import { Button } from "./components/Button";
import { Chevron } from "./components/Chevron";
import { TitleBar } from "./components/TitleBar";
import { DeskContext, errorText, type Desk, type SheetName } from "./desk";
import { Missed } from "./screens/Missed";
import { Parked } from "./screens/Parked";
import { Setup } from "./screens/Setup";
import { Shelf } from "./screens/Shelf";
import { Timetable } from "./screens/Timetable";
import { Today } from "./screens/Today";
import { Workout } from "./screens/Workout";
import { Sheets } from "./sheets/Sheets";

const TABS = [
  { id: "today", name: "Today", Screen: Today },
  { id: "timetable", name: "Timetable", Screen: Timetable },
  { id: "workout", name: "Workout", Screen: Workout },
  { id: "shelf", name: "Shelf", Screen: Shelf },
  { id: "missed", name: "Missed", Screen: Missed },
  { id: "parked", name: "Parked", Screen: Parked },
];

const TOAST_MS = 6000;
const FRESH_MS = 1200;
const CLOCK_MS = 60000;

interface Toast {
  text: string;
  undo: (() => void) | null;
}

export function App() {
  const [view, setView] = useState<View | null>(null);
  const [error, setError] = useState("");
  const [tab, setTab] = useState("today");
  const [sheet, setSheet] = useState<SheetName | null>(null);
  const [toast, setToast] = useState<Toast | null>(null);
  const [motion, setMotion] = useState({ drops: 0, parties: 0 });
  const [isFresh, setFresh] = useState(true);
  const latest = useRef<View | null>(null);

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

  const isLoaded = view !== null;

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
              <Button kind="primary" onClick={refresh}>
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

  function say(text: string) {
    setToast({ text, undo: null });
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

  async function pour(t: TaskView, value: TaskView["value"]) {
    const before = day;
    if (!(await act(pourTask(day.date, t.id, value)))) return;
    const now = latest.current?.day;
    if (!now) return;
    const drop = now.poured > before.poured ? 1 : 0;
    const party = now.isFull && !before.isFull ? 1 : 0;
    setMotion(function bump(m) {
      return { drops: m.drops + drop, parties: m.parties + party };
    });
    function undo() {
      setToast(null);
      void act(pourTask(before.date, t.id, t.value));
    }
    const w = value === 1 ? "Poured" : value === 0.5 ? "Half" : "Taken back";
    setToast({ text: `${w}: ${t.name}`, undo });
  }

  function show(date: string) {
    setMotion({ drops: 0, parties: 0 });
    void act(loadView(date));
  }

  function goTo(id: string) {
    setMotion({ drops: 0, parties: 0 });
    setToast(null);
    setTab(id);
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
    ...motion,
    isFresh,
    act,
    pour,
    show,
    open: setSheet,
    close,
    say,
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
        {t.name}
      </button>
    );
  }

  function isCurrent(t: (typeof TABS)[number]) {
    return t.id === tab;
  }

  const Screen = TABS.find(isCurrent)?.Screen ?? Today;

  return (
    <DeskContext value={desk}>
      {view.isReady ? (
        <div className={styles.app}>
          <TitleBar className={styles.header}>
            <b className={styles.brand}>Strevo</b>
            <nav className={styles.nav} aria-label="Screens">
              {TABS.map(renderTab)}
            </nav>
            <span className={styles.date}>
              <Chevron side="left" label="Previous day" onClick={goBack} />
              <button
                className={styles.dateLabel}
                onClick={goToday}
                aria-label={`${day.label}, go to today`}
                title="Go to today"
              >
                {day.label}
              </button>
              <Chevron side="right" label="Next day" onClick={goOn} />
            </span>
            <button className={styles.settings} onClick={openSettings}>
              Settings
            </button>
            <Button kind="primary" size="small" onClick={openAdd}>
              + Add
            </Button>
          </TitleBar>
          <main key={tab} className={styles.body}>
            <Screen />
          </main>
        </div>
      ) : (
        <Setup />
      )}
      {sheet && <Sheets name={sheet} />}
      {toast && (
        <div className={styles.toast} role="status">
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
