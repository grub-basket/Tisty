import { useEffect, useRef } from "react";
import { mountPlugin } from "./frame";
import { grantsOf, useHosted, viewOf } from "./host";
import { reads } from "./methods";

interface Props {
  readonly plugin?: string;
  readonly view?: string;
  readonly onGone: () => void;
}

export default function PluginStage({ plugin, view, onGone }: Props) {
  const into = useRef<HTMLDivElement>(null);
  const { plugins, loaded } = useHosted();
  const shown = viewOf(plugins, plugin, view);
  const gone = useRef(onGone);
  gone.current = onGone;

  useEffect(() => {
    if (loaded && !shown) gone.current();
  }, [loaded, shown]);

  const owner = shown?.plugin;
  const entry = shown?.item.entry;
  useEffect(() => {
    if (!owner || !entry || !into.current) return;
    const mounted = mountPlugin(
      into.current,
      { id: owner.id, entry },
      { methods: reads(owner.id), grants: grantsOf(owner) },
    );
    mounted.frame.className = "h-full w-full border-0";
    return () => mounted.stop();
  }, [owner, entry]);

  if (!shown) return null;
  return (
    <section aria-label={shown.item.title} className="flex h-full min-h-0 flex-col">
      <header className="flex items-baseline gap-2 px-6 pt-5 pb-3">
        <h1 className="text-[20px] font-semibold text-ink">{shown.item.title}</h1>
        <span className="text-[12.5px] text-faint">{shown.plugin.name}</span>
      </header>
      <div ref={into} className="min-h-0 flex-1" />
    </section>
  );
}
