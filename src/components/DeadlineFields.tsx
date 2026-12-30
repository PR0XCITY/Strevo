import { useEffect, useState, type ChangeEvent } from "react";
import { judgeDeadline, type DeadlineDraft, type VerdictView } from "../api";
import { errorText, useDesk } from "../desk";
import { ChipRow } from "./Chip";
import styles from "./DeadlineFields.module.css";

const HOURS = [1, 2, 4, 6, 10];
const PAUSE_MS = 120;

function hourName(h: number) {
  return `${h} h`;
}

function bySize(a: number, b: number) {
  return a - b;
}

function readDate(d: string) {
  return new Date(`${d}T00:00`)
    .toDateString()
    .replace(/^(\w+) (\w+) 0?(\d+) \d+$/, "$1 $3 $2");
}

function withFirst<T>(l: T[], x: T) {
  return l.includes(x) ? l : [x, ...l];
}

interface Props {
  draft: DeadlineDraft;
  onChange: (d: DeadlineDraft) => void;
}

export function DeadlineFields({ draft, onChange }: Props) {
  const { view } = useDesk();
  const [first] = useState(draft);
  const [verdict, setVerdict] = useState<VerdictView | null>(null);

  useEffect(
    function judge() {
      let isOld = false;
      function show(v: VerdictView) {
        if (!isOld) setVerdict(v);
      }
      function fail(e: unknown) {
        show({
          fit: "short",
          title: "Not yet",
          detail: errorText(e),
          already: null,
        });
      }
      function ask() {
        judgeDeadline(draft).then(show, fail);
      }
      const t = setTimeout(ask, PAUSE_MS);
      return function stop() {
        isOld = true;
        clearTimeout(t);
      };
    },
    [draft],
  );

  function pickKind(kind: string) {
    onChange({ ...draft, kind });
  }

  function pickHours(n: string) {
    onChange({ ...draft, minutes: Math.round(parseFloat(n) * 60) });
  }

  function pickDue(e: ChangeEvent<HTMLInputElement>) {
    if (e.target.value) onChange({ ...draft, due: e.target.value });
  }

  return (
    <>
      <ChipRow
        label="Type"
        names={withFirst(view.deadlineForm.kinds, first.kind)}
        picked={draft.kind}
        onPick={pickKind}
      />
      <label className={styles.due}>
        <b>Due</b>
        <span className={styles.date}>
          <input
            type="date"
            min={view.deadlineForm.first}
            value={draft.due}
            onChange={pickDue}
          />
          <span aria-hidden="true">{readDate(draft.due)}</span>
        </span>
      </label>
      <div className={styles.hours}>
        <b>How long will it take?</b>
        <ChipRow
          label="How long will it take?"
          names={withFirst(HOURS, first.minutes / 60).sort(bySize).map(hourName)}
          picked={hourName(draft.minutes / 60)}
          onPick={pickHours}
        />
      </div>
      <div className={styles.verdict} role="status">
        <b className={verdict ? styles[verdict.fit] : ""}>{verdict?.title}</b>
        <span>{verdict?.detail}</span>
        {verdict?.already && (
          <p className={styles.already}>{verdict.already}</p>
        )}
      </div>
    </>
  );
}
