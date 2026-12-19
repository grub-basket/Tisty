import { callToken, pluginCall, pluginCancel } from "../api/plugins";
import { BridgeRefusal, type Methods, type Refusal } from "./bridge";

// Rust's own words: a busy or stopped call is not a failure of the plugin.
const SAID_BY_TISTY: readonly Refusal[] = ["unknown", "denied", "invalid", "busy", "full"];
const STOPPED_IN_RUST = "cancelled";

export const READS = {
  "tasks.list": "tasks.read",
  "tasks.get": "tasks.read",
  "docs.list": "docs.read",
  "docs.read": "docs.read",
  "links.network": "links.read",
  "links.card": "links.read",
  "platform.wsl.list": "platform.wsl",
} as const;

// The plugin's own store: written by Tisty in Rust, so these too are only passed along.
export const KEEPS = {
  "store.get": "store.own",
  "store.set": "store.own",
  "store.delete": "store.own",
  "store.keys": "store.own",
} as const;

function refused(error: unknown): never {
  if (error === STOPPED_IN_RUST) throw new BridgeRefusal("timeout");
  const code = SAID_BY_TISTY.find((one) => one === error);
  throw new BridgeRefusal(code ?? "failed");
}

function called(plugin: string, name: string, args: unknown, signal?: AbortSignal) {
  const call = callToken();
  const stop = () => void pluginCancel(plugin, call).catch(() => undefined);
  signal?.addEventListener("abort", stop, { once: true });
  return pluginCall(plugin, name, args, call)
    .catch(refused)
    .finally(() => signal?.removeEventListener("abort", stop));
}

// Reach is judged in Rust on what it loads, so these grants carry no `within` of their own.
export function reads(plugin: string): Methods {
  const methods: Record<string, Methods[string]> = {};
  for (const [name, permission] of Object.entries({ ...READS, ...KEEPS })) {
    methods[name] = {
      permission,
      run: (args, signal) => called(plugin, name, args, signal),
    };
  }
  return methods;
}
