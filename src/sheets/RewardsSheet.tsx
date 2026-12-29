import { useState, type SyntheticEvent } from "react";
import { setRewards, type RewardNames } from "../api";
import { Button } from "../components/Button";
import { RewardForm } from "../components/RewardForm";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function RewardsSheet() {
  const { view, act, close } = useDesk();
  const [names, setNames] = useState<RewardNames>({
    day: view.rewards.day ?? "",
    day_home: view.rewards.day_home ?? "",
    week: view.rewards.week ?? "",
    month: view.rewards.month ?? "",
  });

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (await act(setRewards(view.day.date, names))) close();
  }

  return (
    <Sheet title="Your rewards" closeLabel="Cancel" width={760} onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <RewardForm names={names} enjoy={view.enjoy} onChange={setNames} />
        <Button kind="primary" size="large" type="submit" disabled={!names.day.trim()}>
          Save rewards
        </Button>
      </form>
    </Sheet>
  );
}
