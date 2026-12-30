import { useEffect, useState } from "react";
import { askNotifications, readPhone, setPhone, type Phone } from "../api";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { errorText, useDesk } from "../desk";
import { ColourRow } from "./ColourRow";
import styles from "./sheets.module.css";

export function PhoneSection() {
  const { say } = useDesk();
  const [phone, setState] = useState<Phone | null>(null);

  useEffect(function read() {
    function skip() {
      setState(null);
    }
    function refresh() {
      if (!document.hidden) readPhone().then(setState, skip);
    }
    refresh();
    document.addEventListener("visibilitychange", refresh);
    return function stop() {
      document.removeEventListener("visibilitychange", refresh);
    };
  }, []);

  if (!phone) return null;

  async function change(p: Promise<Phone>) {
    try {
      setState(await p);
    } catch (e) {
      say(errorText(e));
    }
  }

  async function pick(reminder: string) {
    await change(setPhone({ reminder }));
    if (phone?.isMuted && reminder !== "Off") await change(askNotifications());
  }

  function allow() {
    void change(askNotifications());
  }

  return (
    <>
      <div className={`${styles.section} ${styles.stacked}`}>
        <span>
          <b>Daily reminder</b>
          <span>One a day, only if something is still empty. Deadlines remind you the evening before.</span>
        </span>
        <ChipRow label="Daily reminder" names={phone.choices} picked={phone.reminder} onPick={pick} />
      </div>
      {phone.isMuted && (
        <div className={styles.muffled}>
          <span role="status">Notifications are off for Strevo, so no reminder can show.</span>
          <Button onClick={allow}>Allow</Button>
        </div>
      )}
      <ColourRow
        picked={phone.colour}
        onPick={function paint(colour) {
          return change(setPhone({ colour }));
        }}
      />
    </>
  );
}
