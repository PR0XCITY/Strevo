import { useEffect, useState } from "react";
import {
  backUpNow,
  exportFile,
  openNotificationSettings,
  readDataStatus,
  readStartup,
  removeAdded,
  setColour,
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
import { COLOURS, showColour } from "../colour";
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

  async function paint(c: Colour) {
    await change(setColour(c));
    showColour(c);
  }

  function renderSwatch(c: (typeof COLOURS)[number]) {
    function pickColour() {
      void paint(c.id);
    }
    return (
      <button
        key={c.id}
        type="button"
        className={styles.swatch}
        data-colour={c.id}
        aria-label={c.name}
        aria-pressed={startup?.colour === c.id}
        title={c.name}
        onClick={pickColour}
      />
    );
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
      <div className={styles.section}>
        <span>
          <b>Colour</b>
          <span>Changes the liquid and the buttons.</span>
        </span>
        <div className={styles.swatches} role="group" aria-label="Colour">
          {COLOURS.map(renderSwatch)}
        </div>
      </div>
    </>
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
    <Sheet title="Settings" width={500} onClose={close}>
      <div>
        {isDesktop && <StartupSection />}
        <HabitList />
        <div className={styles.section}>
          <span>
            <b>Timetable</b>
            <span>
              {view.semester
                ? `${view.semester} is loaded.`
                : "Nothing is loaded."}
            </span>
          </span>
          <Button kind="plain" onClick={openImport}>
            Import a file
          </Button>
        </div>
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
            {status && <span className={styles.path}>{status.folder}</span>}
          </span>
          <Button kind="plain" onClick={backUp}>
            Back up now
          </Button>
        </div>
        {view.added.map(renderAdded)}
      </div>
      <span className={styles.muted}>
        Strevo {status?.version}. Everything stays on this computer.
      </span>
    </Sheet>
  );
}
