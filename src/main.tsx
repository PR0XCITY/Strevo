import "@fontsource-variable/quicksand/wght.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./tokens.css";
import "./base.css";
import { isDesktop, readWindowLabel } from "./window";

function markHidden() {
  document.documentElement.toggleAttribute("data-hidden", document.hidden);
}

document.addEventListener("visibilitychange", markHidden);

async function pickScreen() {
  switch (readWindowLabel()) {
    case "panel":
      return (await import("./popups/Panel")).Panel;
    default:
      return (await import("./App")).App;
  }
}

const r = document.getElementById("root");
if (r) {
  document.documentElement.toggleAttribute("data-popup", readWindowLabel() === "panel");
  document.documentElement.toggleAttribute("data-phone", !isDesktop);
  const Screen = await pickScreen();
  createRoot(r).render(
    <StrictMode>
      <Screen />
    </StrictMode>,
  );
}
