import { useState } from "react";
import { askNetwork, joinCode } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { useLink } from "../link";
import { useScanner } from "../phone/camera";
import styles from "./PairSheet.module.css";

function Camera({ onCode }: { onCode: (s: string) => void }) {
  const { video, isBlocked } = useScanner(onCode);
  if (isBlocked) {
    return (
      <p className={styles.error}>
        The camera is off for Strevo. Allow it in the phone settings, then try again.
      </p>
    );
  }
  return <video ref={video} className={styles.camera} muted playsInline aria-label="Camera" />;
}

type Step = "start" | "scan" | "join" | "done";

export function GuestPair() {
  const { close } = useDesk();
  const { link } = useLink();
  const [step, setStep] = useState<Step>("start");
  const [error, setError] = useState("");

  async function begin() {
    setError("");
    if (await askNetwork()) setStep("scan");
    else setError("Without the network permission this phone cannot reach your PC.");
  }

  async function join(code: string) {
    setStep("join");
    try {
      await joinCode(code);
      setStep("done");
    } catch (e) {
      setError(errorText(e));
      setStep("start");
    }
  }

  return (
    <Sheet
      title={step === "done" ? "Your PC is connected" : "Connect your PC"}
      closeLabel={step === "done" ? "Done" : "Cancel"}
      isTall={step === "scan"}
      onClose={close}
    >
      {step === "start" && (
        <>
          <p className={styles.text}>
            On the PC open Strevo, Settings, Add a phone. Put both on the same network, or the PC on
            this phone&apos;s hotspot.
          </p>
          <p className={styles.quiet}>
            Android asks for the network so this phone can find your PC, and for the camera to read
            the code. Nothing goes to the internet.
          </p>
          <div className={styles.buttons}>
            <Button kind="main" data-first onClick={begin}>
              Scan the code
            </Button>
          </div>
        </>
      )}
      {step === "scan" && (
        <>
          <Camera onCode={join} />
          <p className={styles.quiet}>Point at the code on your PC.</p>
        </>
      )}
      {step === "join" &&
        (link?.code ? (
          <>
            <p className={styles.text}>Check that your PC shows the same number, then confirm there.</p>
            <div className={styles.digits}>{link.code}</div>
          </>
        ) : (
          <p className={styles.text}>Looking for your PC</p>
        ))}
      {step === "done" && (
        <p className={styles.text}>
          Your logs cross over whenever both are on the same network. Away from it, everything keeps
          working here.
        </p>
      )}
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </Sheet>
  );
}
