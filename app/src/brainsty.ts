export {
  brainCard,
  brainFile,
  brainNetwork,
  type Card,
  type Due,
  type FileFacts,
  type Guess,
  type LeftOut,
  type Near,
  type Network,
  type Neuron,
  type NeuronKind,
} from "./api/links";

// The core sends each line's kind as its place in this list.
export const TIES = ["cite", "mention", "structure", "tag", "uses"] as const;

export type Tie = (typeof TIES)[number];

export interface Group {
  id: string;
  name: string;
  color?: string | null;
  agents?: boolean;
}

export const OPENED = "brainsty-opened";

export const taskAddress = (id: string): string => `tisty://task?id=${id}`;
