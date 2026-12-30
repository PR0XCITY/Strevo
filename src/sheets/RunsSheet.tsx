import { runDayAs } from "../api";
import { ChipRow } from "../components/Chip";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { RUNS } from "../screens/Timetable";

export function RunsSheet() {
  const { view, act, close } = useDesk();
  const d = view.day;

  function isRun(n: string) {
    return RUNS[n] === d.runsAs;
  }

  async function pick(n: string) {
    if (await act(runDayAs(d.date, RUNS[n] ?? null))) close();
  }

  return (
    <Sheet title={`${d.label} runs as`} onClose={close}>
      <ChipRow
        label="This day runs as"
        names={Object.keys(RUNS)}
        picked={Object.keys(RUNS).filter(isRun)}
        onPick={pick}
      />
    </Sheet>
  );
}
