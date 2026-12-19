import { BRIDGE_VERSION, type Bridge, openBridge, type Wiring } from "./bridge";
import { kindsOf } from "./events";
import { failed, held, watched } from "./health";
import { theHall } from "./hearing";
import { LOOK_METHOD, LOOK_TIMEOUT_MS, lookNow, onLook } from "./look";

export const PLUGIN_ORIGIN = "http://tisty-plugin.localhost";

const ID = /^[a-z](?:[a-z0-9]|-(?!-))*[a-z0-9]$/;
const SEGMENT = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;

export interface PluginFrame {
  readonly frame: HTMLIFrameElement;
  readonly bridge: Bridge;
  stop(): void;
}

export function pluginAddress(id: string, entry = "index.html") {
  if (id.length < 3 || id.length > 40 || !ID.test(id)) throw new Error(`not a plugin id: ${id}`);
  if (!entry.split("/").every((one) => SEGMENT.test(one)))
    throw new Error(`not a path in a plugin: ${entry}`);
  return `${PLUGIN_ORIGIN}/${id}/${entry}`;
}

let frames = 0;

export function mountPlugin(
  into: HTMLElement,
  plugin: { id: string; entry?: string; hears?: readonly string[] },
  wiring: Wiring,
  lookFrom: HTMLElement = document.documentElement,
): PluginFrame {
  const address = pluginAddress(plugin.id, plugin.entry);
  const frame = into.ownerDocument.createElement("iframe");
  frame.setAttribute("sandbox", "allow-scripts");
  frame.setAttribute("allow", "");
  frame.referrerPolicy = "no-referrer";
  frame.title = plugin.id;

  const channel = new MessageChannel();
  let mounted: PluginFrame | undefined;
  let unwatch = () => {};
  let letGo = () => {};
  let unpinged = () => {};
  let deaf = () => {};
  const bridge = openBridge(channel.port1, {
    ...wiring,
    onStopped: (fault) => {
      unwatch();
      letGo();
      unpinged();
      deaf();
      frame.remove();
      if (fault) void failed(plugin.id, fault);
      wiring.onStopped?.(fault);
    },
  });
  letGo = held(plugin.id, () => bridge.stop());
  unpinged = watched(plugin.id, bridge);
  const hears = kindsOf(plugin.hears);
  if (hears.size) {
    frames += 1;
    deaf = theHall().join(`${plugin.id}#${frames}`, { plugin: plugin.id, bridge, hears });
  }
  // A plugin that does not answer a change of look keeps the one it had; it is told again at the next.
  unwatch = onLook((look) => {
    if (!bridge.stopped) void bridge.call(LOOK_METHOD, look, LOOK_TIMEOUT_MS).catch(() => {});
  }, lookFrom);

  let loads = 0;
  frame.addEventListener("load", () => {
    loads += 1;
    // A later load means the frame navigated: it never gets another port, and the first one carries only this plugin's grants.
    if (loads > 1) {
      void failed(plugin.id, "navigated");
      return mounted?.stop();
    }
    // A frame held to scripts alone has an opaque origin, so "*" is the only target that reaches it; the hello carries only the look and its port.
    const hello = { tisty: BRIDGE_VERSION, kind: "hello", look: lookNow(lookFrom) };
    frame.contentWindow?.postMessage(hello, "*", [channel.port2]); // NOSONAR
  });

  frame.src = address;
  into.append(frame);
  mounted = { frame, bridge, stop: () => bridge.stop() };
  return mounted;
}
