export { docsWithTask, type Mother, mothersOffered } from "./api/tasks";

export interface WithTask {
  id: string;
  title: string;
  open: boolean;
  /// Its line came after its task last closed, so it stays until the next closing.
  waits: boolean;
}

declare module "./core" {
  interface Filed {
    withTask?: WithTask | null;
    namesTask?: boolean;
    /// Away because its task, or the task of the document it is a page of, is closed.
    goneWithTask?: boolean;
  }
}
