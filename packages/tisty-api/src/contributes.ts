import type { ThemeToken } from "./look";
// What a plugin adds to the window, as its manifest declares it and Tisty checked it.
export type BarPlace = "doc" | "tasks";

export interface PluginCommand {
  readonly id: string;
  readonly title: string;
}

export interface PluginView {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly entry: string;
}

export interface PluginBarItem {
  readonly id: string;
  readonly title: string;
  readonly where: BarPlace;
  readonly command: string;
}

export interface PluginBlock {
  readonly language: string;
  readonly title: string;
  readonly entry: string;
}

export interface Contributes {
  readonly commands: readonly PluginCommand[];
  readonly views: readonly PluginView[];
  readonly bars: readonly PluginBarItem[];
  readonly blocks: readonly PluginBlock[];
}

export interface OpenPlugin {
  readonly id: string;
  readonly name: string;
  readonly contributes: Contributes;
  readonly granted: readonly string[];
  // The kinds of event the person let it hear; its frames are told of each, with no answer expected.
  readonly hears?: readonly string[];
  // Its colours, checked by Tisty: by mode, each token to its #hex. A mode it leaves out stays Tisty's.
  readonly theme?: PluginTheme;
}

export interface PluginTheme {
  readonly light: Readonly<Partial<Record<ThemeToken, string>>>;
  readonly dark: Readonly<Partial<Record<ThemeToken, string>>>;
}

// What the window sends a plugin's main page when the person runs one of its commands.
export interface CommandAsked {
  readonly command: string;
  readonly doc?: string;
  readonly task?: string;
}
