import { useEffect, useRef } from "react";
import { mountPlugin } from "./frame";
import { grantsOf, useHosted, viewOf } from "./host";
import { reads } from "./methods";
import { opens } from "./opening";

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
    // A view the person already left may not move the window when its answer comes late.
    let here = true;
    const mounted = mountPlugin(
      into.current,
      { id: owner.id, entry, hears: owner.hears },
      { methods: { ...reads(owner.id), ...opens(owner.id, () => here) }, grants: grantsOf(owner) },
    );
    mounted.frame.className = "h-full w-full border-0";
    return () => {
      here = false;
      mounted.stop();
    };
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
