import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import "./base.css";

const r = document.getElementById("root");
if (r) {
  createRoot(r).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
