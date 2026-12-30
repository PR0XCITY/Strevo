import type { Colour } from "../api";
import { COLOURS, showColour } from "../colour";
import styles from "./sheets.module.css";

interface Props {
  picked: Colour;
  onPick: (c: Colour) => Promise<void>;
}

export function ColourRow({ picked, onPick }: Props) {
  function renderSwatch(c: (typeof COLOURS)[number]) {
    async function pick() {
      await onPick(c.id);
      showColour(c.id);
    }
    return (
      <button
        key={c.id}
        type="button"
        className={styles.swatch}
        data-colour={c.id}
        aria-label={c.name}
        aria-pressed={picked === c.id}
        title={c.name}
        onClick={pick}
      />
    );
  }

  return (
    <div className={styles.section}>
      <span>
        <b>Colour</b>
        <span>Changes the liquid and the buttons.</span>
      </span>
      <div className={styles.swatches} role="group" aria-label="Colour">
        {COLOURS.map(renderSwatch)}
      </div>
    </div>
  );
}
