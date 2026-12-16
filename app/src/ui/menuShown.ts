import type { Choice } from "./Menu";

// A menu the sheet opens: where it stands, what it offers, and how it reads when nothing matches.
export type MenuShown = {
  x: number;
  y: number;
  top?: number;
  right?: number;
  choices: Choice[];
  label?: string;
  find?: string;
  foot?: string;
  row?: Choice[];
  none?: (sought: string) => string;
  wide?: number;
  tallest?: number;
  unpicked?: (sought?: string) => void;
};
