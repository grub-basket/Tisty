import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";
import { prepare } from "../words";

await prepare("es");

window.matchMedia ??= ((query: string) => ({
  matches: false,
  media: query,
  onchange: null,
  addEventListener: () => {},
  removeEventListener: () => {},
  addListener: () => {},
  removeListener: () => {},
  dispatchEvent: () => false,
})) as unknown as typeof window.matchMedia;

afterEach(() => {
  cleanup();
  history.replaceState(null, "");
});
