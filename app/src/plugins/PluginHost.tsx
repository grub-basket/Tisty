import { useEffect, useRef } from "react";
import type { OpenPlugin } from "tisty-api";
import { pluginsOpen } from "../api/plugins";
import { BridgeRefusal } from "./bridge";
import { mountPlugin, type PluginFrame } from "./frame";
import { COMMAND_METHOD, grantsOf, offered, setOpen, setRunner } from "./host";
import { reads } from "./methods";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
}

// The main page of each plugin with commands runs here, out of sight, and answers them.
export default function PluginHost({ load = pluginsOpen }: Props) {
  const keep = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let live = true;
    const frames = new Map<string, PluginFrame>();
    setRunner((plugin, asked) => {
      const frame = frames.get(plugin);
      if (!frame) return Promise.reject(new BridgeRefusal("stopped"));
      return frame.bridge.call(COMMAND_METHOD, asked);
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
              { methods: reads(plugin.id), grants: grantsOf(plugin) },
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
