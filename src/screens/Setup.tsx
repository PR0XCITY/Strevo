import { useState } from "react";
import {
  finishSetup,
  importFile,
  pickFile,
  setEnjoy,
  setRewards,
  type Preview,
  type RewardNames,
} from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { EnjoyPicker } from "../components/EnjoyPicker";
import { ImportPreview, startingParts } from "../components/ImportPreview";
import { Rack, Stand } from "../components/Rack";
import { RewardForm } from "../components/RewardForm";
import { TitleBar } from "../components/TitleBar";
import { errorText, useDesk } from "../desk";
import { measureShelf } from "../shapes";
import { isDesktop, thisDevice } from "../window";
import styles from "./Setup.module.css";

const STEPS = 3;
const SCALE = 1.5;
const HEADS = ["What do you actually enjoy?", "What do you get for it?", "Your classes come first"];

export function Setup() {
  const { view, act, open } = useDesk();
  const [step, setStep] = useState(0);
  const [enjoy, setLiked] = useState(view.enjoy);
  const [rewards, setNames] = useState<RewardNames>({
    day: view.rewards.day ?? "",
    day_home: view.rewards.day_home ?? "",
    week: view.rewards.week ?? "",
    month: view.rewards.month ?? "",
  });
  const [file, setFile] = useState<Preview | null>(null);
  const [parts, setParts] = useState<Record<string, number>>({});
  const [error, setError] = useState("");
  const [isBusy, setBusy] = useState(false);

  async function choose() {
    setBusy(true);
    try {
      const p = await pickFile();
      if (p) {
        setFile(p);
        setError("");
        if (p.kind === "profile") {
          setParts(startingParts(p.series));
          if (!enjoy.length) setLiked(p.enjoy);
          setNames({
            day: rewards.day || (p.rewards.day ?? ""),
            day_home: rewards.day_home || (p.rewards.day_home ?? ""),
            week: rewards.week || (p.rewards.week ?? ""),
            month: rewards.month || (p.rewards.month ?? ""),
          });
        }
      }
    } catch (e) {
      setError(errorText(e));
    }
    setBusy(false);
  }

  async function finish() {
    const d = view.day.date;
    setBusy(true);
    if (file?.kind === "export") {
      await act(importFile(null, {}));
    } else if (
      (await act(setEnjoy(d, enjoy))) &&
      (await act(setRewards(d, rewards))) &&
      (!file || (await act(importFile(null, parts))))
    ) {
      await act(finishSetup());
    }
    setBusy(false);
  }

  function connect() {
    open("pair");
  }

  function goBack() {
    setStep(step - 1);
  }

  function goOn() {
    if (step < STEPS - 1) setStep(step + 1);
    else void finish();
  }

  const isRestoring = file?.kind === "export";
  const isStuck = [
    !enjoy.length,
    !rewards.day.trim(),
    !file && !view.hasProfile,
  ][step];
  const hasFile = file !== null;

  return (
    <div className={styles.page}>
      <TitleBar>
        <span className={styles.brand}>Strevo</span>
      </TitleBar>
      <div className={styles.scroll}>
        <main className={styles.setup}>
          <div key={step} className={styles.step}>
            <div className={styles.top}>
              Step {step + 1} of {STEPS}
            </div>
            <h1>{HEADS[step]}</h1>
            {step === 0 && (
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
                <button className={styles.link} disabled={isBusy} onClick={choose}>
                  {hasFile ? "Your file is ready. Choose another" : "I have a Strevo file"}
                </button>
              </>
            )}
            {step === 1 && (
              <>
                <p className={styles.lead}>
                  Something small for one good day, something bigger for keeping it up.
                </p>
                <RewardForm names={rewards} enjoy={enjoy} onChange={setNames} />
              </>
            )}
            {step === 2 && (
              <>
                <p className={styles.lead}>
                  {hasFile || view.hasProfile
                    ? "Your calendar is in too, so holidays, exams and lab exams already change the plan."
                    : `Choose your Strevo file. It holds your timetable, holidays, exams and habits, and it stays on ${thisDevice}.`}
                </p>
                {file && <ImportPreview preview={file} parts={parts} onParts={setParts} />}
                {hasFile ? (
                  <button className={styles.link} disabled={isBusy} onClick={choose}>
                    Choose another file
                  </button>
                ) : (
                  <span>
                    <Button disabled={isBusy} onClick={choose}>
                      Choose file
                    </Button>
                  </span>
                )}
              </>
            )}
            {error && (
              <p role="alert" className={styles.error}>
                {error}
              </p>
            )}
            <div className={styles.buttons}>
              {step > 0 && (
                <Button onClick={goBack}>
                  Back
                </Button>
              )}
              {isRestoring && step < STEPS - 1 ? (
                <Button kind="main" disabled={isBusy} onClick={finish}>
                  Bring my data back
                </Button>
              ) : (
                <Button kind="main" disabled={isStuck || isBusy} onClick={goOn}>
                  {step < STEPS - 1 ? "Next" : "Start"}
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
                  percent={Math.round(((step + 1) / STEPS) * 100)}
                  label={`Step ${step + 1} of ${STEPS}`}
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
