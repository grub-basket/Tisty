// The links a plugin may see: only the tasks and documents its approved reads reach, and what ties them.
export type NeuronKind = "doc" | "page" | "task" | "tag" | "file";

export interface Neuron {
  readonly id: string;
  readonly kind: NeuronKind;
  readonly title: string;
  readonly group?: string;
  readonly state?: string;
  readonly when?: string;
}

export interface LeftOut {
  readonly nodes: number;
  readonly edges: number;
}

// Both ends, the score in thousandths and the words both share.
export type Guess = readonly [number, number, number, string];

// Each line's kind is its place in ["cite", "mention", "structure", "tag", "uses"].
export interface Network {
  readonly nodes: readonly Neuron[];
  readonly edges: readonly (readonly [number, number, number])[];
  readonly near?: number;
  readonly left_out?: LeftOut;
  readonly alike?: readonly Guess[];
}

export interface LinkMethods {
  "links.network": { args: { near?: string }; value: Network | null };
}
