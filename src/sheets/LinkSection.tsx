import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { removeDevice, setAddress, type LinkView } from "../api";
import { Button } from "../components/Button";
import { errorText, useDesk } from "../desk";
import { useLink } from "../link";
import { isDesktop } from "../window";
import styles from "./sheets.module.css";

function AddressForm({ onDone }: { onDone: () => void }) {
  const { say } = useDesk();
  const [text, setText] = useState("");

  function type(e: ChangeEvent<HTMLInputElement>) {
    setText(e.target.value);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    try {
      await setAddress(text);
      onDone();
    } catch (x) {
      say(errorText(x));
    }
  }

  return (
    <form className={styles.address} onSubmit={save}>
      <input
        aria-label="Address of your PC"
        placeholder="192.168.43.12"
        inputMode="decimal"
        maxLength={40}
        value={text}
        onChange={type}
      />
      <Button type="submit" disabled={!text.trim()}>
        Use it
      </Button>
    </form>
  );
}

export function LinkSection() {
  const { open, say } = useDesk();
  const { link, setLink } = useLink();
  const [isTyping, setTyping] = useState(false);
  if (!link) return null;

  function pair() {
    open("pair");
  }

  function flipTyping() {
    setTyping(!isTyping);
  }

  function renderDevice(d: LinkView["devices"][number]) {
    async function remove() {
      try {
        setLink(await removeDevice(d.device));
      } catch (e) {
        say(errorText(e));
      }
    }
    return (
      <div key={d.device} className={styles.section}>
        <span>
          <b>{d.name}</b>
          <span>{d.line}</span>
        </span>
        {!isDesktop && (
          <Button kind="plain" aria-expanded={isTyping} onClick={flipTyping}>
            Address
          </Button>
        )}
        <Button kind="plain" aria-label={`Remove ${d.name}`} onClick={remove}>
          Remove
        </Button>
      </div>
    );
  }

  const hasPc = !isDesktop && link.devices.length > 0;
  return (
    <>
      {link.devices.map(renderDevice)}
      {isTyping && hasPc && <AddressForm onDone={flipTyping} />}
      {!hasPc && (
        <div className={styles.section}>
          <span>
            <b>{isDesktop ? "Phone" : "Your PC"}</b>
            <span>
              {isDesktop
                ? "Keep Strevo on your phone in step, with no account."
                : "Keep both in step, with no account."}
            </span>
          </span>
          <Button kind="plain" onClick={pair}>
            {isDesktop ? "Add a phone" : "Connect"}
          </Button>
        </div>
      )}
    </>
  );
}
