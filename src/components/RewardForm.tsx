import { useState, type ChangeEvent } from "react";
import type { RewardNames } from "../api";
import { rewardIdeas } from "../ideas";
import { ChipRow } from "./Chip";
import styles from "./RewardForm.module.css";

const TIERS = [
  { id: "day", name: "After a full day", size: 0 },
  { id: "week", name: "After 5 full days", size: 1 },
  { id: "month", name: "After a strong month", size: 2 },
] as const;

interface Props {
  names: RewardNames;
  enjoy: string[];
  onChange: (n: RewardNames) => void;
}

export function RewardForm({ names, enjoy, onChange }: Props) {
  const [isAsked, setAsked] = useState(false);
  const hasHome = isAsked || names.day_home !== "";

  function askHome() {
    setAsked(true);
  }

  function typeHome(e: ChangeEvent<HTMLInputElement>) {
    setAsked(true);
    onChange({ ...names, day_home: e.target.value });
  }

  function renderTier(t: (typeof TIERS)[number]) {
    function type(e: ChangeEvent<HTMLInputElement>) {
      onChange({ ...names, [t.id]: e.target.value });
    }
    function pick(n: string) {
      onChange({ ...names, [t.id]: n });
    }
    return (
      <div key={t.id} className={styles.tier}>
        <label className={`${styles.line} ${styles[t.id]}`}>
          <span>{t.name}</span>
          <input
            placeholder="Pick one below, or type your own"
            maxLength={120}
            value={names[t.id]}
            onChange={type}
          />
        </label>
        <div className={styles.chips}>
          <ChipRow
            label={`Ideas, ${t.name.toLowerCase()}`}
            names={rewardIdeas(enjoy, t.size)}
            picked={names[t.id]}
            onPick={pick}
          >
            {t.id === "day" && !hasHome && (
              <button type="button" className={styles.ask} onClick={askHome}>
                + Different at home?
              </button>
            )}
          </ChipRow>
        </div>
        {t.id === "day" && hasHome && (
          <label className={styles.line}>
            <span className={styles.home}>When you're at home</span>
            <input
              placeholder="Something you only have at home"
              maxLength={120}
              value={names.day_home}
              onChange={typeHome}
            />
          </label>
        )}
      </div>
    );
  }

  return <>{TIERS.map(renderTier)}</>;
}
