import "@fontsource-variable/red-hat-display/wght.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./tokens.css";
import "./base.css";
import { readWindowLabel } from "./window";

function markHidden() {
  document.documentElement.toggleAttribute("data-hidden", document.hidden);
}

document.addEventListener("visibilitychange", markHidden);

async function pickScreen() {
  switch (readWindowLabel()) {
    case "panel":
      return (await import("./popups/Panel")).Panel;
    case "nudge":
      return (await import("./popups/Nudge")).Nudge;
    default:
      return (await import("./App")).App;
  }
}

const r = document.getElementById("root");
if (r) {
  const l = readWindowLabel();
  document.documentElement.toggleAttribute("data-popup", l === "panel" || l === "nudge");
  const Screen = await pickScreen();
  createRoot(r).render(
    <StrictMode>
      <Screen />
    </StrictMode>,
  );
}
