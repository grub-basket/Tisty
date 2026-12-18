// The window's colors and language, handed to every plugin frame so it can look like Tisty.
export type ThemeToken =
  | "bg"
  | "panel"
  | "rail"
  | "desk"
  | "sheet"
  | "ink"
  | "soft"
  | "faint"
  | "accent"
  | "line"
  | "hair"
  | "hover"
  | "active"
  | "accent-soft";

export interface Look {
  readonly theme: Readonly<Record<ThemeToken, string>>;
  readonly dark: boolean;
  readonly language: string;
}

export interface Hello {
  readonly tisty: number;
  readonly kind: "hello";
  readonly look: Look;
}

// A doc by its docs.list id, or by the id links.* give a doc or a page node.
export type OpenAsked =
  | { readonly task: string; readonly doc?: never }
  | { readonly doc: string; readonly task?: never };
