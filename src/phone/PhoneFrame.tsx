import type { ComponentType } from "react";
import { NextButton } from "../screens/Today";
import { IconButton } from "../components/IconButton";
import { useDesk } from "../desk";
import { useLink } from "../link";
import { Inbox } from "../screens/Inbox";
import { Missed } from "../screens/Missed";
import { Parked } from "../screens/Parked";
import { useBack } from "./back";
import { PhoneFood } from "./PhoneFood";
import { PhoneMore } from "./PhoneMore";
import styles from "./PhoneFrame.module.css";
import { PhoneSemester } from "./PhoneSemester";
import { PhoneShelf } from "./PhoneShelf";
import { PhoneToday } from "./PhoneToday";
import { PhoneWeek } from "./PhoneWeek";
import { PhoneWorkout } from "./PhoneWorkout";

const TABS = [
  { id: "today", name: "Today", path: "M10 2.5C10 2.5 15.5 9 15.5 12.3A5.5 5.2 0 0 1 4.5 12.3C4.5 9 10 2.5 10 2.5Z" },
  { id: "week", name: "Week", path: "M3.5 5H16.5V16.5H3.5ZM3.5 8.5H16.5M7 3V6M13 3V6" },
  { id: "workout", name: "Workout", path: "M2.5 10.5H6L8.3 5L11.7 15.5L14 10.5H17.5" },
  {
    id: "shelf",
    name: "Shelf",
    path: "M8 2.5H12V5H8ZM7 7H13A2.5 2.5 0 0 1 15.5 9.5V14.5A2.5 2.5 0 0 1 13 17H7A2.5 2.5 0 0 1 4.5 14.5V9.5A2.5 2.5 0 0 1 7 7Z",
  },
  { id: "more", name: "More", path: "M4.5 6H15.5M4.5 10H15.5M4.5 14H11" },
];

const SCREENS: Record<string, ComponentType<{ goTo: (id: string) => void }>> = {
  today: PhoneToday,
  week: PhoneWeek,
  workout: PhoneWorkout,
  shelf: PhoneShelf,
  more: PhoneMore,
  food: PhoneFood,
  inbox: Inbox,
  missed: Missed,
  parked: Parked,
  semester: PhoneSemester,
};

interface Props {
  tab: string;
  goTo: (id: string) => void;
}

export function PhoneFrame({ tab, goTo }: Props) {
  const { view, show, open } = useDesk();
  const { link } = useLink();
  useBack(tab, goTo);

  function goToday() {
    show(view.today);
  }

  function openAdd() {
    open("add");
  }

  function isCurrent(t: (typeof TABS)[number]) {
    return t.id === tab;
  }

  const current = TABS.some(isCurrent) ? tab : "more";

  function renderTab(t: (typeof TABS)[number]) {
    function pick() {
      goTo(t.id);
    }
    return (
      <button
        key={t.id}
        className={styles.tab}
        aria-current={t.id === current ? "page" : undefined}
        onClick={pick}
      >
        <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
          <path
            d={t.path}
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
        {t.name}
      </button>
    );
  }

  const Screen = SCREENS[tab] ?? PhoneToday;

  return (
    <div className={styles.app}>
      <main key={tab} className={styles.body}>
        <header className={styles.top}>
          <div className={styles.text}>
            <button className={styles.date} aria-label={`${view.day.label}, go to today`} onClick={goToday}>
              {view.day.label}
            </button>
            <span className={styles.line} role="status">
              {link?.line}
            </span>
          </div>
          <span className={styles.add}>
            <IconButton icon="add" label="Add" isTinted onClick={openAdd} />
          </span>
        </header>
        <Screen goTo={goTo} />
      </main>
      {tab === "today" && (
        <div className={styles.next}>
          <NextButton />
        </div>
      )}
      <nav className={styles.nav} aria-label="Screens">
        {TABS.map(renderTab)}
      </nav>
    </div>
  );
}
