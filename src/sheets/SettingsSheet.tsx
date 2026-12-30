import { useEffect, useState } from "react";
import {
  backUpNow,
  exportFile,
  openNotificationSettings,
  readDataStatus,
  readStartup,
  removeAdded,
  setNudgeMinutes,
  setStartup,
  type AddedItem,
  type DataStatus,
  type Startup,
} from "../api";
import { Button } from "../components/Button";
import { Chip, ChipRow } from "../components/Chip";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { isDesktop } from "../window";
import { HabitList } from "./HabitList";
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
      <Button size="small" aria-label={`Remove ${i.name}`} onClick={remove}>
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

  return (
    <div className={`${styles.section} ${styles.startup}`}>
      <span id="startup">
        <b>Start with Windows</b>
        <span>Sits in the tray. No window pops up.</span>
      </span>
      <div role="group" aria-labelledby="startup">
        <Chip name={startup.isOn ? "On" : "Off"} isOn={startup.isOn} onPick={toggle} />
      </div>
      <span>
        <span>First nudge, after you log in</span>
      </span>
      <ChipRow
        label="First nudge, after you log in"
        names={startup.choices.map(minuteName)}
        picked={minuteName(startup.minutes)}
        onPick={pick}
      />
      {startup.isMuted && (
        <>
          <span role="status">
            <span>Notifications for Strevo are off in Windows, so no nudge can show.</span>
          </span>
          <Button size="small" onClick={openWindows}>
            Open Windows settings
          </Button>
        </>
      )}
    </div>
  );
}

export function SettingsSheet() {
  const { view, open, close, say } = useDesk();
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

  async function save() {
    try {
      const n = await exportFile();
      if (n) say(`Saved as ${n}`);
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
    <Sheet title="Settings" width={600} onClose={close}>
      <div className={styles.section}>
        <span>
          <b>Timetable and habits</b>
          <span>{view.semester ? `${view.semester} is loaded.` : "Nothing is loaded."}</span>
        </span>
        <Button size="small" onClick={openImport}>
          Import a file
        </Button>
      </div>
      <div className={styles.section}>
        <span>
          <b>Your data</b>
          <span>Save everything to one file you keep.</span>
        </span>
        <Button size="small" onClick={save}>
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
          {status && <span className={styles.path}>{status.folder}</span>}
        </span>
        <Button size="small" onClick={backUp}>
          Back up now
        </Button>
      </div>
      {isDesktop && <StartupSection />}
      <HabitList />
      {view.added.map(renderAdded)}
      <span className={styles.muted}>
        Strevo {status?.version}. Everything stays on this computer.
      </span>
    </Sheet>
  );
}
