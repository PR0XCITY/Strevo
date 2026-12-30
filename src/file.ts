import { useState } from "react";
import { pickFile, type Preview } from "./api";
import { startingParts } from "./components/ImportPreview";
import { errorText } from "./desk";

export type Parts = Record<string, number>;

export function useFile(onPicked?: (p: Preview) => void) {
  const [file, setFile] = useState<Preview | null>(null);
  const [parts, setParts] = useState<Parts>({});
  const [problem, setProblem] = useState("");
  const [isBusy, setBusy] = useState(false);

  async function choose() {
    setBusy(true);
    try {
      const p = await pickFile();
      if (p) {
        setFile(p);
        setParts(p.kind === "profile" ? startingParts(p.series) : {});
        setProblem("");
        onPicked?.(p);
      }
    } catch (e) {
      setFile(null);
      setProblem(errorText(e));
    }
    setBusy(false);
  }

  function drop() {
    setFile(null);
    setProblem("");
  }

  return { file, parts, setParts, problem, isBusy, choose, drop };
}

export type PickedFile = ReturnType<typeof useFile>;
