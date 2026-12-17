import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./src/App";
import { prepare } from "./src/words";
import "./src/mobile.css";

const dark = window.matchMedia("(prefers-color-scheme: dark)");
const shaded = () => {
  const root = document.documentElement;
  root.dataset.theme = dark.matches ? "dark" : "light";
  root.classList.toggle("dark", dark.matches);
  window.dispatchEvent(new Event("tisty-theme"));
};
shaded();
dark.addEventListener("change", shaded);

document.addEventListener("contextmenu", (event) => event.preventDefault());

const root = document.getElementById("root");
void prepare().then(() => {
  if (root)
    createRoot(root).render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
});
