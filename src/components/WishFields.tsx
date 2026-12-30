import type { WishDraft } from "../api";
import { rewardIdeas } from "../ideas";
import { ChipRow } from "./Chip";
import { Stepper } from "./Stepper";
import styles from "./WishFields.module.css";

const TIERS = [
  { id: "day", name: "A full day", size: 0 },
  { id: "week", name: "5 full days", size: 1 },
  { id: "month", name: "20 full days", size: 2 },
] as const;

const PLACES = [
  { id: "any", name: "Anywhere" },
  { id: "away", name: "Away from home" },
  { id: "home", name: "At home" },
] as const;

const TIMES = ["Every time", "Just once"];
const TIMERS = ["No timer", "With a timer"];
const USUAL_MINUTES = 30;

function nameOf(x: { name: string }) {
  return x.name;
}

interface Props {
  draft: WishDraft;
  enjoy: string[] | null;
  onChange: (d: WishDraft) => void;
}

export function emptyWish(tier: WishDraft["tier"]): WishDraft {
  return { id: null, tier, name: "", place: "any", timer_minutes: null, once: false };
}

export function WishFields({ draft, enjoy, onChange }: Props) {
  function isTier(t: { id: string }) {
    return t.id === draft.tier;
  }
  function isPlace(p: { id: string }) {
    return p.id === draft.place;
  }
  const tier = TIERS.find(isTier) ?? TIERS[0];

  function pickIdea(name: string) {
    onChange({ ...draft, name });
  }

  function pickTier(n: string) {
    for (const t of TIERS) if (t.name === n) onChange({ ...draft, tier: t.id });
  }

  function pickTimes(n: string) {
    onChange({ ...draft, once: n === TIMES[1] });
  }

  function pickPlace(n: string) {
    for (const p of PLACES) if (p.name === n) onChange({ ...draft, place: p.id });
  }

  function pickTimer(n: string) {
    onChange({ ...draft, timer_minutes: n === TIMERS[0] ? null : USUAL_MINUTES });
  }

  function setMinutes(timer_minutes: number) {
    onChange({ ...draft, timer_minutes });
  }

  return (
    <>
      {enjoy && (
        <ChipRow
          label="Ideas"
          names={rewardIdeas(enjoy, tier.size)}
          picked={draft.name}
          onPick={pickIdea}
        />
      )}
      <div className={styles.group}>
        <b>After</b>
        <ChipRow label="After" names={TIERS.map(nameOf)} picked={tier.name} onPick={pickTier} />
      </div>
      <div className={styles.group}>
        <b>How often</b>
        <ChipRow
          label="How often"
          names={TIMES}
          picked={TIMES[draft.once ? 1 : 0] ?? ""}
          onPick={pickTimes}
        />
      </div>
      {draft.tier === "day" && (
        <div className={styles.group}>
          <b>Where</b>
          <ChipRow
            label="Where"
            names={PLACES.map(nameOf)}
            picked={PLACES.find(isPlace)?.name ?? ""}
            onPick={pickPlace}
          />
        </div>
      )}
      <div className={styles.group}>
        <b>Timer</b>
        <div className={styles.timer}>
          <ChipRow
            label="Timer"
            names={TIMERS}
            picked={TIMERS[draft.timer_minutes === null ? 0 : 1] ?? ""}
            onPick={pickTimer}
          />
          {draft.timer_minutes !== null && (
            <Stepper
              what="minutes"
              unit="min"
              value={draft.timer_minutes}
              least={5}
              most={720}
              step={5}
              onChange={setMinutes}
            />
          )}
        </div>
      </div>
    </>
  );
}
