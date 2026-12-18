import { useEffect, useRef } from "react";
import type { OpenAsked, OpenPlugin } from "tisty-api";
import { pluginsOpen } from "../api/plugins";
import { BridgeRefusal } from "./bridge";
import { mountPlugin, type PluginFrame } from "./frame";
import { COMMAND_METHOD, grantsOf, offered, setOpen, setRunner } from "./host";
import { reads } from "./methods";
import { type Found, opens, setOpener } from "./opening";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
  readonly onOpen?: (asked: OpenAsked) => Found | undefined;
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
      return frame.bridge.call(COMMAND_METHOD, asked).finally(() => count(plugin, -1));
    });
    void load()
      .catch(() => [])
      .then((plugins) => {
        if (!live || !keep.current) return;
        setOpen(plugins);
        for (const plugin of plugins) {
          if (offered(plugin).commands.length === 0) continue;
          frames.set(
            plugin.id,
            mountPlugin(
              keep.current,
              { id: plugin.id },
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
