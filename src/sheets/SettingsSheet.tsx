import { useEffect, useState } from "react";
import {
  backUpNow,
  exportFile,
  openNotificationSettings,
  readDataStatus,
  readStartup,
  removeAdded,
  setColour,
  setFood,
  setNudgeMinutes,
  setStartup,
  type AddedItem,
  type Colour,
  type DataStatus,
  type Startup,
} from "../api";
import { Button } from "../components/Button";
import { Chip, ChipRow } from "../components/Chip";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { isDesktop, thisDevice } from "../window";
import { ConnectionList } from "./ConnectionRows";
import { AboutSection } from "./AboutSection";
import { ColourRow } from "./ColourRow";
import { HabitList } from "./HabitList";
import { LinkSection } from "./LinkSection";
import { PhoneSection } from "./PhoneSection";
import styles from "./sheets.module.css";

function AddedRow({ item: i }: { item: AddedItem }) {
  const { view, act } = useDesk();
  function remove() {
    void act(removeAdded(view.day.date, i.kind, i.id));
  }
  return (
    <div className={styles.section}>
      <span>
        <b>{i.name}</b>
        <span>{i.detail}</span>
      </span>
      <Button kind="plain" aria-label={`Remove ${i.name}`} onClick={remove}>
        Remove
      </Button>
    </div>
  );
}

function renderAdded(i: AddedItem) {
  return <AddedRow key={i.id} item={i} />;
}

function minuteName(n: number) {
  return `${n} min`;
}

function StartupSection() {
  const { say } = useDesk();
  const [startup, setState] = useState<Startup | null>(null);

  useEffect(function read() {
    function skip() {
      setState(null);
    }
    function refresh() {
      readStartup().then(setState, skip);
    }
    refresh();
    window.addEventListener("focus", refresh);
    return function stop() {
      window.removeEventListener("focus", refresh);
    };
  }, []);

  if (!startup) return null;

  async function change(p: Promise<Startup>) {
    try {
      setState(await p);
    } catch (e) {
      say(errorText(e));
    }
  }

  function toggle() {
    void change(setStartup(!startup?.isOn));
  }

  function pick(n: string) {
    void change(setNudgeMinutes(parseInt(n, 10)));
  }

  async function openWindows() {
    try {
      await openNotificationSettings();
    } catch (e) {
      say(errorText(e));
    }
  }

  function paint(c: Colour) {
    return change(setColour(c));
  }

  return (
    <>
      <div className={styles.section}>
        <span id="startup">
          <b>Start with Windows</b>
          <span>Sits in the tray. No window opens.</span>
        </span>
        <div role="group" aria-labelledby="startup">
          <Chip
            name={startup.isOn ? "On" : "Off"}
            isOn={startup.isOn}
            onPick={toggle}
          />
        </div>
      </div>
      <div className={styles.section}>
        <span>
          <b>First nudge</b>
          <span>After you log in.</span>
        </span>
        <ChipRow
          label="First nudge, after you log in"
          names={startup.choices.map(minuteName)}
          picked={minuteName(startup.minutes)}
          onPick={pick}
        />
      </div>
      {startup.isMuted && (
        <div className={styles.muffled}>
          <span role="status">
            Notifications for Strevo are off in Windows, so no nudge can show.
          </span>
          <Button onClick={openWindows}>Open Windows settings</Button>
        </div>
      )}
      <ColourRow picked={startup.colour} onPick={paint} />
    </>
  );
}

export function SettingsSheet() {
  const { view, act, open, close, say } = useDesk();
  const [status, setStatus] = useState<DataStatus | null>(null);
  const [error, setError] = useState("");

  useEffect(function readStatus() {
    function fail(e: unknown) {
      setError(errorText(e));
    }
    readDataStatus().then(setStatus, fail);
  }, []);

  function openImport() {
    open("import");
  }

  function openWeek() {
    open("week");
  }

  function openFoodFile() {
    open("foodfile");
  }

  function flipFood() {
    void act(setFood(view.day.date, !view.food));
  }

  function openPack() {
    open("pack");
  }

  function leaveTimetable() {
    open("leave");
  }

  async function save() {
    try {
      const n = await exportFile();
      if (n !== null) say(n ? `Saved as ${n}` : "Saved.");
    } catch (e) {
      say(errorText(e));
    }
  }

  async function backUp() {
    try {
      setStatus(await backUpNow());
      say("Backed up.");
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <Sheet title="Settings" width={500} isTall onClose={close}>
      <div>
        {!isDesktop && <LinkSection />}
        {isDesktop ? <StartupSection /> : <PhoneSection />}
        {isDesktop && <LinkSection />}
        {isDesktop && <HabitList />}
        {!view.setup.hasFileHabits && (
          <div className={styles.section}>
            <span>
              <b>{view.hasProfile ? "Pick habits" : "Your week"}</b>
              <span>{view.hasProfile ? "Add one, or let one go." : view.setup.line}</span>
            </span>
            <Button
              kind="plain"
              aria-label={view.hasProfile ? "Change your habits" : "Change your habits and week"}
              onClick={openWeek}
            >
              Change
            </Button>
          </div>
        )}
        <div className={styles.section}>
          <span id="food">
            <b>Food</b>
            <span>A tab for what you ate and what fits next. It never pours ml.</span>
          </span>
          <div role="group" aria-labelledby="food">
            <Chip name={view.food ? "On" : "Off"} isOn={view.food !== null} onPick={flipFood} />
          </div>
        </div>
        <div className={styles.section}>
          <span>
            <b>Your food list</b>
            <span>Foods, meals, targets and logs, as one text you can change anywhere.</span>
          </span>
          <Button kind="plain" onClick={openFoodFile}>
            Update with JSON
          </Button>
        </div>
        <ConnectionList />
        <div className={styles.section}>
          <span>
            <b>Timetable</b>
            <span>
              {view.hasProfile
                ? `${view.semester} is loaded.`
                : "Do your days follow one? Strevo can plan around it."}
            </span>
          </span>
          {view.hasProfile && (
            <Button kind="plain" aria-label="Remove your timetable" onClick={leaveTimetable}>
              Remove
            </Button>
          )}
          <Button kind="plain" onClick={openImport}>
            {view.hasProfile ? "Import a file" : "Add one"}
          </Button>
        </div>
        {view.hasProfile && (
          <div className={styles.section}>
            <span>
              <b>Class pack</b>
              <span>Your classes, holidays and exams for classmates. Nothing personal goes in.</span>
            </span>
            <Button kind="plain" onClick={openPack}>
              Look inside
            </Button>
          </div>
        )}
        <div className={styles.section}>
          <span>
            <b>Your data</b>
            <span>Save everything to one file you keep.</span>
          </span>
          <Button kind="plain" onClick={save}>
            Export
          </Button>
        </div>
        <div className={styles.section}>
          <span>
            <b>Backup</b>
            <span>
              {error && `${error} `}
              Every day by itself, the last 7 are kept.
              {status?.lastBackup && ` Last one ${status.lastBackup}.`}
            </span>
            {status && isDesktop && <span className={styles.path}>{status.folder}</span>}
          </span>
          <Button kind="plain" onClick={backUp}>
            Back up now
          </Button>
        </div>
        {view.added.map(renderAdded)}
        <AboutSection version={status?.version ?? ""} />
      </div>
      <span className={styles.muted}>
        Your plan stays on {thisDevice}.
      </span>
    </Sheet>
  );
}
