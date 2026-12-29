import "@fontsource-variable/red-hat-display/wght.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import "./tokens.css";
import "./base.css";

function markHidden() {
  document.documentElement.toggleAttribute("data-hidden", document.hidden);
}

document.addEventListener("visibilitychange", markHidden);

const r = document.getElementById("root");
if (r) {
  createRoot(r).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
