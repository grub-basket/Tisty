import { pluginCall } from "../api/plugins";
import { BridgeRefusal, type Methods, type Refusal } from "./bridge";

const SAID_BY_TISTY: readonly Refusal[] = ["unknown", "denied", "invalid"];

export const READS = {
  "tasks.list": "tasks.read",
  "tasks.get": "tasks.read",
  "docs.list": "docs.read",
  "docs.read": "docs.read",
  "links.network": "links.read",
  "links.card": "links.read",
} as const;

function refused(error: unknown): never {
  const code = SAID_BY_TISTY.find((one) => one === error);
  throw new BridgeRefusal(code ?? "failed");
}

// Reach is judged in Rust on what it loads, so these grants carry no `within` of their own.
export function reads(plugin: string): Methods {
  const methods: Record<string, Methods[string]> = {};
  for (const [name, permission] of Object.entries(READS)) {
    methods[name] = {
      permission,
      run: (args) => pluginCall(plugin, name, args).catch(refused),
    };
  }
  return methods;
}
