// What a plugin's reads give back: only what its approved reach lets it see.
export interface Body {
  readonly text: string;
  readonly cut: boolean;
}

export interface TaskCard {
  readonly id: string;
  readonly title: string;
  readonly done: boolean;
  readonly list: string | null;
}

export interface StepCard {
  readonly text: string;
  readonly done: boolean;
}

export interface TaskRead extends TaskCard {
  readonly description: string | null;
  readonly steps: readonly StepCard[];
  readonly page: Body | null;
}

export interface DocCard {
  readonly id: string;
  readonly title: string | null;
  readonly folder: string | null;
}

export interface DocRead extends DocCard {
  readonly body: Body;
}

export interface ReadMethods {
  "tasks.list": { args: { list?: string }; value: TaskCard[] };
  "tasks.get": { args: { id: string }; value: TaskRead };
  "docs.list": { args: { folder?: string }; value: DocCard[] };
  "docs.read": { args: { id: string }; value: DocRead };
}
