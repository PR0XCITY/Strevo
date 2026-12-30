import { useDesk } from "../desk";
import { Icon } from "../components/Icon";
import { Head } from "../components/Head";
import styles from "./PhoneMore.module.css";

interface RowProps {
  name: string;
  detail: string;
  onPick: () => void;
}

function Row({ name, detail, onPick }: RowProps) {
  return (
    <button className={styles.row} onClick={onPick}>
      <span>
        <b>{name}</b>
        <span>{detail}</span>
      </span>
      <Icon name="right" />
    </button>
  );
}

export function PhoneMore({ goTo }: { goTo: (id: string) => void }) {
  const { view, open } = useDesk();

  let missed = 0;
  for (const t of view.day.tasks) if (t.value !== 1) missed += 1;

  function goMissed() {
    goTo("missed");
  }

  function goFood() {
    goTo("food");
  }

  function goInbox() {
    goTo("inbox");
  }

  function goParked() {
    goTo("parked");
  }

  function goSemester() {
    goTo("semester");
  }

  function openHabits() {
    open("habits");
  }

  function openSettings() {
    open("settings");
  }

  const n = view.ideas.length;
  const k = view.inbox.finds.length;
  return (
    <>
      <Head title="More" />
      {view.food && <Row name="Food" detail={view.food.title} onPick={goFood} />}
      <Row name="Inbox" detail={k ? `${k} ${k === 1 ? "find" : "finds"} to look at` : "Nothing new"} onPick={goInbox} />
      <Row name="Missed" detail={missed ? `${missed} still empty` : "Nothing missed"} onPick={goMissed} />
      <Row name="Parked" detail={n ? `${n} ${n === 1 ? "idea" : "ideas"} corked` : "Nothing parked yet"} onPick={goParked} />
      {view.hasProfile && (
        <Row name="Semester" detail={view.semester || "Classes, papers and free days"} onPick={goSemester} />
      )}
      <Row name="Your habits" detail="Switch them on or off, or edit them" onPick={openHabits} />
      <Row name="Settings" detail="Your PC, reminders, LeetCode and data" onPick={openSettings} />
    </>
  );
}
