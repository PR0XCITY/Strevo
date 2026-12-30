import { useState } from "react";
import {
  finishSetup,
  importFile,
  saveWeek,
  setEnjoy,
  setRewards,
  type Preview,
  type RewardNames,
  type WeekDraft,
} from "../api";
import { Bottle } from "../components/Bottle";
import { BusyForm } from "../components/BusyForm";
import { Button } from "../components/Button";
import { EnjoyPicker } from "../components/EnjoyPicker";
import { FileProblem } from "../components/FileProblem";
import { HabitPicker } from "../components/HabitPicker";
import { ImportPreview } from "../components/ImportPreview";
import { MadeForYou } from "../components/MadeForYou";
import { Rack, Stand } from "../components/Rack";
import { RewardForm } from "../components/RewardForm";
import { TitleBar } from "../components/TitleBar";
import { useDesk } from "../desk";
import { useFile } from "../file";
import { measureShelf } from "../shapes";
import { isDesktop } from "../window";
import styles from "./Setup.module.css";

type Step = "enjoy" | "reward" | "file" | "habits" | "week";

const SCALE = 1.5;
const FILE_STEP = 2;
const HEADS: Record<Step, string> = {
  enjoy: "What do you actually enjoy?",
  reward: "What do you get for it?",
  file: "Your classes come first",
  habits: "What do you want to keep up?",
  week: "What does your week look like?",
};

function listSteps(file: Preview | null, hasProfile: boolean, needsHabits: boolean): Step[] {
  if (file) {
    const isBare = file.kind === "profile" && !file.hasHabits;
    return ["enjoy", "reward", "file", ...(isBare ? (["habits"] as const) : [])];
  }
  if (hasProfile) return ["enjoy", "reward", ...(needsHabits ? (["habits"] as const) : [])];
  return ["enjoy", "reward", "habits", "week"];
}

export function Setup() {
  const { view, act, open } = useDesk();
  const [at, setAt] = useState(0);
  const [isMaking, setMaking] = useState(false);
  const [enjoy, setLiked] = useState(view.enjoy);
  const [rewards, setNames] = useState<RewardNames>({
    day: view.rewards.day ?? "",
    day_home: view.rewards.day_home ?? "",
    week: view.rewards.week ?? "",
    month: view.rewards.month ?? "",
  });
  const [week, setWeek] = useState<WeekDraft>({
    habits: view.setup.habits,
    busy: view.setup.busy,
    freeFrom: view.setup.freeFrom,
  });
  const picked = useFile(takeIdeas);
  const [isSaving, setSaving] = useState(false);
  const { file, parts, setParts } = picked;

  function takeIdeas(p: Preview) {
    if (p.kind !== "profile") return;
    if (!enjoy.length) setLiked(p.enjoy);
    setNames({
      day: rewards.day || (p.rewards.day ?? ""),
      day_home: rewards.day_home || (p.rewards.day_home ?? ""),
      week: rewards.week || (p.rewards.week ?? ""),
      month: rewards.month || (p.rewards.month ?? ""),
    });
  }

  const steps = listSteps(file, view.hasProfile, view.setup.needsHabits);
  const step = steps[at] ?? "enjoy";
  const isLast = at === steps.length - 1;
  const isRestoring = file?.kind === "export";
  const isBusy = isSaving || picked.isBusy;
  const isStuck =
    (step === "enjoy" && !enjoy.length) ||
    (step === "reward" && !rewards.day.trim()) ||
    (step === "habits" && !week.habits.length);

  async function save() {
    const d = view.day.date;
    if (isRestoring) return act(importFile(null, {}));
    return (
      (await act(setEnjoy(d, enjoy))) &&
      (await act(setRewards(d, rewards))) &&
      (!file || (await act(importFile(null, parts)))) &&
      (!steps.includes("habits") || (await act(saveWeek(d, week)))) &&
      (await act(finishSetup()))
    );
  }

  async function finish() {
    setSaving(true);
    await save();
    setSaving(false);
  }

  function connect() {
    open("pair");
  }

  function make() {
    setMaking(true);
  }

  function takeMade() {
    setMaking(false);
    if (at > 0) setAt(FILE_STEP);
  }

  function goBack() {
    if (isMaking) setMaking(false);
    else setAt(at - 1);
  }

  function goOn() {
    if (isLast) void finish();
    else setAt(at + 1);
  }

  function goWithout() {
    picked.drop();
    setAt(FILE_STEP);
  }

  function pickHabits(habits: string[]) {
    setWeek({ ...week, habits });
  }

  function renderStep() {
    if (step === "enjoy") {
      return (
        <>
          <p className={styles.lead}>
            Pick anything you look forward to after a long day. Your rewards come from here.
          </p>
          {!isDesktop && (
            <button className={styles.link} onClick={connect}>
              Strevo is on my PC already. Connect it
            </button>
          )}
          <EnjoyPicker picked={enjoy} onChange={setLiked} />
          <div className={styles.ways}>
            <b>{file ? "Your file is ready" : "Do your days follow a timetable?"}</b>
            <p>
              {file
                ? "You see what is inside in a moment."
                : "Strevo can plan around it. If not, just go on, it takes a minute."}
            </p>
            <div className={styles.row}>
              {!file && (
                <button className={styles.link} onClick={make}>
                  Make it from photos
                </button>
              )}
              <button className={styles.link} disabled={isBusy} onClick={picked.choose}>
                {file ? "Choose another file" : "I have a Strevo file or class pack"}
              </button>
            </div>
          </div>
          <FileProblem problem={picked.problem} />
        </>
      );
    }
    if (step === "reward") {
      return (
        <>
          <p className={styles.lead}>
            Something small for one good day, something bigger for keeping it up.
          </p>
          <RewardForm names={rewards} enjoy={enjoy} onChange={setNames} />
        </>
      );
    }
    if (step === "file") {
      return (
        <>
          <p className={styles.lead}>
            {isRestoring
              ? "This file holds everything you saved."
              : "Check it once. Holidays and exams already change the plan."}
          </p>
          {file && <ImportPreview preview={file} parts={parts} onParts={setParts} />}
          <div className={styles.row}>
            <button className={styles.link} disabled={isBusy} onClick={picked.choose}>
              Choose another file
            </button>
            <button className={styles.link} onClick={goWithout}>
              Go on without it
            </button>
          </div>
          <FileProblem problem={picked.problem} />
        </>
      );
    }
    if (step === "habits") {
      return (
        <>
          <p className={styles.lead}>
            Three or four is plenty. You can add more once these feel easy.
          </p>
          <HabitPicker choices={view.setup.choices} picked={week.habits} onChange={pickHabits} />
        </>
      );
    }
    return (
      <>
        <p className={styles.lead}>
          Work, school, kids, shifts, whatever fills your day. Strevo plans around it.
        </p>
        <BusyForm week={week} times={view.setup.times} onChange={setWeek} />
        <button className={styles.link} onClick={make}>
          My days follow a timetable
        </button>
      </>
    );
  }

  return (
    <div className={styles.page}>
      <TitleBar>
        <span className={styles.brand}>Strevo</span>
      </TitleBar>
      <div className={styles.scroll}>
        <main className={styles.setup}>
          <div key={isMaking ? "making" : step} className={styles.step}>
            <div className={styles.top}>
              Step {at + 1} of {steps.length}
            </div>
            <h1>{isMaking ? "Made for you" : HEADS[step]}</h1>
            {isMaking ? (
              <>
                <p className={styles.lead}>
                  {file
                    ? "This is what Strevo read. Check it against your photos."
                    : "An AI chat you already use can turn photos of your timetable into a file for Strevo."}
                </p>
                <MadeForYou picked={picked} />
              </>
            ) : (
              renderStep()
            )}
            <div className={styles.buttons}>
              {(at > 0 || isMaking) && <Button onClick={goBack}>Back</Button>}
              {isMaking ? (
                file && (
                  <Button kind="main" disabled={isBusy} onClick={takeMade}>
                    Use this file
                  </Button>
                )
              ) : isRestoring ? (
                <Button kind="main" disabled={isBusy} onClick={finish}>
                  Bring my data back
                </Button>
              ) : (
                <Button kind="main" disabled={isStuck || isBusy} onClick={goOn}>
                  {isLast ? "Start" : "Next"}
                </Button>
              )}
            </div>
          </div>
          <div className={styles.bottle}>
            <Rack height={measureShelf(["round"], SCALE)}>
              <Stand isLit>
                <Bottle
                  shape="round"
                  scale={SCALE}
                  percent={Math.round(((at + 1) / steps.length) * 100)}
                  label={`Step ${at + 1} of ${steps.length}`}
                  isLit
                />
              </Stand>
            </Rack>
          </div>
        </main>
      </div>
    </div>
  );
}
