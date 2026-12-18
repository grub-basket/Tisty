export interface Folded {
  id: string;
  name: string;
  parent: string | null;
  icon: string | null;
  color?: string | null;
  holds: number;
  /// The folder's own mark: only the one that was shelved offers to come back.
  archived: boolean;
  /// What the archive holds, the folders above it counted in.
  away: boolean;
  /// Inside a computer's own folder of Agents: whose it is, and the computer's name on that folder alone.
  agents?: { computer?: string; mine: boolean; room: boolean };
}

export interface Marked {
  at: string;
  said: string;
  via?: string | null;
  reason?: string | null;
  instead?: string | null;
}

export interface IdeaMarked {
  heading: string;
  text: string;
  mark: Marked;
}

export interface Compaction {
  at: string;
  via?: string | null;
}

export interface Filed {
  id: string;
  file: string;
  title: string;
  told?: boolean;
  bytes?: number | null;
  wrote?: string | null;
  folder: string | null;
  pageOf?: string | null;
  /// The document's own mark, which is what its own menu can answer for.
  archived: boolean;
  /// What the archive holds, the folder above it counted in.
  away: boolean;
  locked?: boolean;
  gone?: boolean;
  guest?: string | null;
  editing?: boolean;
  tags?: string[];
  flagged?: Marked | null;
  ideasFlagged?: IdeaMarked[];
  compacted?: Compaction | null;
  folderWas?: string[] | null;
  lang?: string | null;
  /// The anchor of the languages it is one of, and its place among them.
  tongue?: [string, number] | null;
  /// Joined to a group whose language it says is kept by another, so it shows on its own.
  tongueApart?: boolean;
}

export interface Papers {
  folders: Folded[];
  docs: Filed[];
  trashed?: number;
}
