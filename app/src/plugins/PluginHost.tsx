import { useEffect, useRef } from "react";
import type { OpenAsked, OpenPlugin } from "tisty-api";
import { pluginsOpen } from "../api/plugins";
import { BridgeRefusal } from "./bridge";
import { kindsOf } from "./events";
import { mountPlugin, type PluginFrame } from "./frame";
import { answered, failed, faultOf, worked } from "./health";
import { COMMAND_METHOD, grantsOf, offered, setOpen, setRunner, useHosted } from "./host";
import { reads } from "./methods";
import { type Found, opens, setOpener } from "./opening";
import { useThemeChosen, wearTheme } from "./theming";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
  readonly onOpen?: (asked: OpenAsked) => Found | undefined;
}

// A plugin's main page runs out of sight when it answers commands, or when it hears events and has no view
// to hear them in: one with views hears through the views the person has open.
export function inTheBack(plugin: OpenPlugin): boolean {
  const { commands, views } = offered(plugin);
  return commands.length > 0 || (kindsOf(plugin.hears).size > 0 && views.length === 0);
}

// The main page of each plugin with commands runs here, out of sight, and answers them.
export default function PluginHost({ load = pluginsOpen, onOpen }: Props) {
  const keep = useRef<HTMLDivElement>(null);
  const opened = useRef(onOpen);
  opened.current = onOpen;

  useEffect(() => {
    setOpener((asked) => opened.current?.(asked));
    return () => setOpener(null);
  }, []);

  const { plugins } = useHosted();
  const wanted = useThemeChosen();
  useEffect(() => {
    wearTheme(plugins);
    return () => wearTheme([]);
  }, [plugins, wanted]);

  useEffect(() => {
    let live = true;
    const frames = new Map<string, PluginFrame>();
    const running = new Map<string, number>();
    const count = (plugin: string, by: number) =>
      running.set(plugin, (running.get(plugin) ?? 0) + by);
    setRunner((plugin, asked) => {
      const frame = frames.get(plugin);
      if (!frame) return Promise.reject(new BridgeRefusal("stopped"));
      count(plugin, 1);
      // A command answered in time shows the plugin works; silence or garbage counts against it.
      return frame.bridge
        .call(COMMAND_METHOD, asked)
        .then(
          (value) => {
            worked(plugin);
            return value;
          },
          (error: unknown) => {
            const fault = faultOf(error);
            if (fault) void failed(plugin, fault);
            else if (answered(error)) worked(plugin);
            throw error;
          },
        )
        .finally(() => count(plugin, -1));
    });
    void load()
      .catch(() => [])
      .then((plugins) => {
        if (!live || !keep.current) return;
        setOpen(plugins);
        for (const plugin of plugins) {
          if (!inTheBack(plugin)) continue;
          frames.set(
            plugin.id,
            mountPlugin(
              keep.current,
              { id: plugin.id, hears: plugin.hears },
              {
                // Out of sight, a plugin moves the window only while one of its commands runs.
                methods: {
                  ...reads(plugin.id),
                  ...opens(plugin.id, () => (running.get(plugin.id) ?? 0) > 0),
                },
                grants: grantsOf(plugin),
              },
            ),
          );
        }
      });
    return () => {
      live = false;
      setRunner(null);
      setOpen(null);
      for (const frame of frames.values()) frame.stop();
    };
  }, [load]);

  return <div ref={keep} hidden aria-hidden="true" />;
}
