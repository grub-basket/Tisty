import type { Held } from "./api/documents";
import type { Viewed } from "./core";

export {
  formulaDrawn,
  type Held,
  type InPlace,
  type PiecePlace,
  pieceInPlace,
  piecePutBack,
  pieceSave,
  viewPiece,
} from "./api/documents";

export type PieceShowing = {
  kind: "piece";
  held: Held;
  source: string;
  from: Viewed | null;
  code: boolean;
  writable: boolean;
};
