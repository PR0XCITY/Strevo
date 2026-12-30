import { useEffect, useState } from "react";
import {
  checkUpdates,
  installUpdate,
  openPage,
  readCount,
  readUpdates,
  setCount,
  setWeeklyCheck,
  type CountState,
  type Page,
  type UpdateState,
} from "../api";
import { Button } from "../components/Button";
import { Chip } from "../components/Chip";
import { errorText, useDesk } from "../desk";
import { isDesktop } from "../window";
import styles from "./sheets.module.css";

function ignore() {
  return null;
}

function UpdateRows({ version }: { version: string }) {
  const { say } = useDesk();
  const [state, setState] = useState<UpdateState | null>(null);
  const [line, setLine] = useState("");
  const [isBusy, setBusy] = useState(false);

  useEffect(function read() {
    readUpdates().then(setState, ignore);
  }, []);

  async function run(p: Promise<UpdateState>, busy: string) {
    setBusy(true);
    setLine(busy);
    try {
      const n = await p;
      setState(n);
      setLine(n.found ? "" : "You have the newest version.");
    } catch (e) {
      setLine(errorText(e));
    }
    setBusy(false);
  }

  function check() {
    void run(checkUpdates(), "Asking GitHub.");
  }

  function install() {
    void run(installUpdate(), "Downloading. Strevo closes and opens again by itself.");
  }

  async function flip() {
    try {
      setState(await setWeeklyCheck(!state?.isWeekly));
    } catch (e) {
      say(errorText(e));
    }
  }

  const rest = state?.isWeekly ? "Checked once a week." : "Checked only when you ask.";
  const ready = state?.found ? `Strevo ${state.found} is ready to install.` : rest;
  return (
    <>
      <div className={styles.section}>
        <span>
          <b>Strevo {version}</b>
          <span role="status">{line || ready}</span>
        </span>
        {state?.found ? (
          <div>
            <Button disabled={isBusy} onClick={install}>
              Install
            </Button>
          </div>
        ) : (
          <Button kind="plain" disabled={isBusy} onClick={check}>
            Check for updates
          </Button>
        )}
      </div>
      <div className={styles.section}>
        <span id="weekly">
          <b>Check every week</b>
          <span>Asks GitHub for the newest version number. Nothing about you is sent.</span>
        </span>
        <div role="group" aria-labelledby="weekly">
          <Chip name={state?.isWeekly ? "On" : "Off"} isOn={state?.isWeekly ?? false} onPick={flip} />
        </div>
      </div>
    </>
  );
}

function CountRow() {
  const { say } = useDesk();
  const [count, setState] = useState<CountState | null>(null);

  useEffect(function read() {
    readCount().then(setState, ignore);
  }, []);

  if (!count) return null;

  async function flip() {
    try {
      setState(await setCount(!count?.isOn));
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <>
      <div className={styles.section}>
        <span id="count">
          <b>Count me</b>
          <span>Once a week, this message and nothing else.</span>
        </span>
        <div role="group" aria-labelledby="count">
          <Chip name={count.isOn ? "On" : "Off"} isOn={count.isOn} onPick={flip} />
        </div>
      </div>
      <pre className={`${styles.code} ${styles.wrapped}`} tabIndex={0}>
        {count.message}
      </pre>
    </>
  );
}

export function AboutSection({ version }: { version: string }) {
  const { open, say } = useDesk();

  async function visit(p: Page) {
    try {
      await openPage(p);
    } catch (e) {
      say(errorText(e));
    }
  }

  function openDownloads() {
    void visit("downloads");
  }

  function openPrivacy() {
    void visit("privacy");
  }

  function openFeedback() {
    open("feedback");
  }

  function openLicences() {
    open("licences");
  }

  function openErase() {
    open("erase");
  }

  return (
    <>
      {isDesktop ? (
        <UpdateRows version={version} />
      ) : (
        <div className={styles.section}>
          <span>
            <b>Strevo {version}</b>
            <span>New versions are on the download page.</span>
          </span>
          <Button kind="plain" onClick={openDownloads}>
            Open page
          </Button>
        </div>
      )}
      <CountRow />
      <div className={styles.section}>
        <span>
          <b>Feedback</b>
          <span>Say what is missing or what broke.</span>
        </span>
        <Button kind="plain" onClick={openFeedback}>
          Send feedback
        </Button>
      </div>
      <div className={styles.section}>
        <span>
          <b>About</b>
          <span>What Strevo keeps, and what it is built with.</span>
        </span>
        <Button kind="plain" onClick={openPrivacy}>
          Privacy
        </Button>
        <Button kind="plain" onClick={openLicences}>
          Licences
        </Button>
      </div>
      <div className={styles.section}>
        <span>
          <b>Delete everything</b>
          <span>Start again from nothing, backups included.</span>
        </span>
        <Button kind="plain" aria-label="Delete everything" onClick={openErase}>
          Delete
        </Button>
      </div>
    </>
  );
}
