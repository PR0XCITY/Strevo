import type { Preview, ProfilePreview, SeriesLine } from "../api";
import { DateSections } from "./DateSections";
import { Icon } from "./Icon";
import { thisDevice } from "../window";
import styles from "./ImportPreview.module.css";

type Parts = Record<string, number>;

export function startingParts(l: SeriesLine[]): Parts {
  const p: Parts = {};
  for (const s of l) p[s.id] = s.done;
  return p;
}

function renderDay(d: ProfilePreview["days"][number]) {
  return (
    <div key={d.name} className={styles.day}>
      <b>{d.name}</b>
      <span>{d.courses}</span>
      <span className={styles.free}>{d.free}</span>
    </div>
  );
}

interface Props {
  preview: Preview;
  parts: Parts;
  onParts: (p: Parts) => void;
}

export function ImportPreview({ preview, parts, onParts }: Props) {
  function renderSeries(s: SeriesLine) {
    const n = parts[s.id] ?? s.done;
    function less() {
      onParts({ ...parts, [s.id]: n - 1 });
    }
    function more() {
      onParts({ ...parts, [s.id]: n + 1 });
    }
    return (
      <div key={s.id} className={styles.series}>
        <span>
          <b>{s.name}</b>
          <small>How many parts are done, before today?</small>
        </span>
        <button
          type="button"
          className={styles.step}
          aria-label={`One less, ${s.name}`}
          disabled={n <= 0}
          onClick={less}
        >
          <Icon name="less" />
        </button>
        <span className={styles.count} aria-live="polite">
          {n} of {s.total}
        </span>
        <button
          type="button"
          className={styles.step}
          aria-label={`One more, ${s.name}`}
          disabled={n >= s.total}
          onClick={more}
        >
          <Icon name="more" />
        </button>
      </div>
    );
  }

  if (preview.kind === "export") {
    return (
      <p>
        This is your own data, saved on {preview.made}, with {preview.logs} logs. Anything newer on{" "}
        {thisDevice} stays.
      </p>
    );
  }
  return (
    <div>
      {preview.isPack && (
        <p className={styles.pack}>A class pack. It holds classes, holidays and exams, nothing else.</p>
      )}
      {preview.days.map(renderDay)}
      <DateSections sections={preview.dates} />
      {preview.series.map(renderSeries)}
    </div>
  );
}
