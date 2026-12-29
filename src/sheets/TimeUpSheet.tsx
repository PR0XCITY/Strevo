import { useEffect } from "react";
import { endReward, type TimerView } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useNow } from "../countdown";
import { useDesk } from "../desk";
import { askForAttention } from "../window";

export function TimeUpSheet({ timer: t }: { timer: TimerView }) {
  const { view, act } = useDesk();
  const isOver = useNow(t.ends) >= t.ends;

  useEffect(
    function callTime() {
      if (isOver) askForAttention();
    },
    [isOver],
  );

  function end() {
    void act(endReward(view.day.date, t.tier, t.period));
  }

  if (!isOver) return null;
  return (
    <Sheet title="Time's up" width={440} onClose={end}>
      <p>{t.name} is over. Stopping on time is what keeps it a reward.</p>
      <Button kind="primary" size="large" data-first onClick={end}>
        Got it
      </Button>
    </Sheet>
  );
}
