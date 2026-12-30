import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { pickInbox, setLeetcode, stopInbox, type ConnectionsView } from "../api";
import { Button } from "../components/Button";
import { useConnections } from "../connections";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

type Change = (p: Promise<ConnectionsView>) => Promise<boolean>;

function LeetCodeRow({ state: s, change }: { state: ConnectionsView["leetcode"]; change: Change }) {
  const [isTyping, setTyping] = useState(false);
  const [name, setName] = useState("");

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function flip() {
    if (s.username) void change(setLeetcode(null));
    else setTyping(!isTyping);
  }

  async function connect(e: SyntheticEvent) {
    e.preventDefault();
    if (!(await change(setLeetcode(name)))) return;
    setTyping(false);
    setName("");
  }

  return (
    <>
      <div className={styles.section}>
        <span>
          <b>LeetCode{s.username && `, ${s.username}`}</b>
          <span role="status">{s.line}</span>
        </span>
        <Button
          kind="plain"
          aria-label={s.username ? "Disconnect LeetCode" : "Connect LeetCode"}
          aria-expanded={s.username ? undefined : isTyping}
          onClick={flip}
        >
          {s.username ? "Disconnect" : "Connect"}
        </Button>
      </div>
      {isTyping && !s.username && (
        <form className={styles.address} onSubmit={connect}>
          <input
            autoFocus
            aria-label="Your public LeetCode username"
            placeholder="Your public username, never a password"
            autoCapitalize="none"
            autoComplete="off"
            spellCheck={false}
            maxLength={60}
            value={name}
            onChange={type}
          />
          <Button type="submit" disabled={!name.trim()}>
            Connect
          </Button>
        </form>
      )}
    </>
  );
}

function InboxRow({ state: s, change }: { state: NonNullable<ConnectionsView["inbox"]>; change: Change }) {
  function pick() {
    void change(pickInbox());
  }

  function stop() {
    void change(stopInbox());
  }

  return (
    <div className={styles.section}>
      <span>
        <b>Inbox folder</b>
        <span role="status">{s.line}</span>
        {s.folder && <span className={styles.path}>{s.folder}</span>}
      </span>
      {s.folder && (
        <Button kind="plain" aria-label="Stop reading the inbox folder" onClick={stop}>
          Stop
        </Button>
      )}
      <Button kind="plain" aria-label="Choose the inbox folder" onClick={pick}>
        {s.folder ? "Change" : "Choose"}
      </Button>
    </div>
  );
}

export function ConnectionList() {
  const { open } = useDesk();
  const { connections: c, change } = useConnections();
  if (!c) return null;

  function openClaude() {
    open("claude");
  }

  return (
    <>
      <LeetCodeRow state={c.leetcode} change={change} />
      {c.claude && (
        <div className={styles.section}>
          <span>
            <b>Claude</b>
            <span>
              {c.claude.isOn
                ? "It can read your plan and leave suggestions."
                : "Ask it about your day, and let it suggest a week."}
            </span>
          </span>
          <Button kind="plain" aria-label="Connect Claude" onClick={openClaude}>
            {c.claude.isOn ? "Open" : "Connect"}
          </Button>
        </div>
      )}
      {c.inbox && <InboxRow state={c.inbox} change={change} />}
    </>
  );
}
