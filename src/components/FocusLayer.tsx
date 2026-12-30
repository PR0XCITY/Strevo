import { useEffect, useRef, useState, type SyntheticEvent } from "react";
import type { FocusOption, FocusPlan, FocusView, Level } from "../api";
import { clockText, secondsLeft, useNow } from "../countdown";
import { askForAttention } from "../window";
import { Button } from "./Button";
import { FocusBottle } from "./FocusBottle";
import styles from "./FocusLayer.module.css";
import { Plank } from "./Plank";
import { Stepper } from "./Stepper";
import { TitleBar } from "./TitleBar";

const MINUTE = 60000;

interface PickProps {
  name: string;
  plan: FocusPlan;
  onStart: (minutes: number, level: Level | null) => void;
  onQuit: () => void;
}

function Pick({ name, plan: p, onStart, onQuit }: PickProps) {
  function isUsual(o: FocusOption) {
    return o.minutes === p.minutes;
  }
  const [minutes, setMinutes] = useState(p.minutes);
  const [level, setLevel] = useState(p.options.find(isUsual)?.level ?? null);

  function start() {
    onStart(minutes, level);
  }

  function renderOption(o: FocusOption) {
    function pick() {
      setMinutes(o.minutes);
      setLevel(o.level);
    }
    const on = o.level ? o.level === level : o.minutes === minutes;
    return (
      <button key={o.name} className={styles.option} aria-pressed={on} onClick={pick}>
        <b>{o.name}</b>
        <span>{o.detail}</span>
      </button>
    );
  }

  return (
    <>
      <FocusBottle percent={0} text={`${minutes}:00`} line="ready when you are" />
      <Plank className={styles.plank} />
      <h1 className={styles.name}>{name}</h1>
      <p className={styles.line}>{p.ask}</p>
      <div className={styles.options} role="group" aria-label={p.ask}>
        {p.options.map(renderOption)}
      </div>
      <div className={styles.stepper}>
        <Stepper
          what="minutes"
          unit="min"
          value={minutes}
          least={p.least}
          most={p.most}
          step={p.step}
          onChange={setMinutes}
        />
      </div>
      <div className={styles.buttons}>
        <Button kind="main" className={styles.main} data-first onClick={start}>
          Start
        </Button>
        <Button kind="plain" onClick={onQuit}>
          Not now
        </Button>
      </div>
    </>
  );
}

interface RunProps {
  focus: FocusView;
  onEnd: (result: "full" | "half" | "left") => void;
}

function Run({ focus: f, onEnd }: RunProps) {
  const now = useNow(f.ends);
  const total = secondsLeft(f.ends, f.started);
  const left = Math.min(total, secondsLeft(f.ends, now));
  const isOver = left === 0;
  const isHalf = now >= f.halfAt;

  useEffect(
    function callTime() {
      if (isOver) askForAttention();
    },
    [isOver],
  );

  function finish() {
    onEnd("full");
  }

  function stopHalf() {
    onEnd("half");
  }

  function leave() {
    onEnd("left");
  }

  let line = `Half a pour unlocks in ${Math.ceil((f.halfAt - now) / MINUTE)} min.`;
  if (isHalf) line = "Only this. Nothing else exists until it ends.";
  if (isOver) line = "Time. Stop here or keep going, both count.";

  return (
    <>
      <FocusBottle
        percent={(1 - left / total) * 100}
        text={clockText(left)}
        line={`left of ${Math.round(total / 60)} min`}
        isWaving={!isOver}
      />
      <Plank className={styles.plank} />
      <h1 className={styles.name}>{f.name}</h1>
      <p className={styles.line} role="status">
        {line}
      </p>
      <div className={styles.buttons}>
        <Button kind="main" className={styles.main} onClick={finish}>
          {f.doneLabel}
        </Button>
        <Button kind="plain" disabled={!isHalf} onClick={stopHalf}>
          {isOver ? "Stop here, count it as half" : "Stop, count it as half"}
        </Button>
        <Button kind="plain" onClick={leave}>
          Leave
        </Button>
      </div>
    </>
  );
}

interface Props {
  name: string;
  plan: FocusPlan | null;
  focus: FocusView | null;
  onStart: PickProps["onStart"];
  onQuit: PickProps["onQuit"];
  onEnd: RunProps["onEnd"];
}

export function FocusLayer({ name, plan, focus, onStart, onQuit, onEnd }: Props) {
  const r = useRef<HTMLDialogElement>(null);
  const isRunning = focus !== null;

  useEffect(
    function openLayer() {
      const d = r.current;
      if (!d) return;
      if (!d.open) d.showModal();
      (d.querySelector<HTMLElement>("[data-first]") ?? d).focus();
    },
    [isRunning],
  );

  function hold(e: SyntheticEvent) {
    if (isRunning) e.preventDefault();
  }

  function closed() {
    if (isRunning) r.current?.showModal();
    else onQuit();
  }

  return (
    <dialog
      ref={r}
      tabIndex={-1}
      className={styles.layer}
      aria-label={`Focus, ${focus?.name ?? name}`}
      onCancel={hold}
      onClose={closed}
    >
      <TitleBar>
        <span className={styles.brand}>Strevo</span>
      </TitleBar>
      <div className={styles.body}>
        {focus ? (
          <Run key={focus.id} focus={focus} onEnd={onEnd} />
        ) : (
          plan && <Pick name={name} plan={plan} onStart={onStart} onQuit={onQuit} />
        )}
      </div>
    </dialog>
  );
}
