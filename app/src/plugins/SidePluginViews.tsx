import Glyph from "../ui/Glyph";
import type { Chosen } from "../views";
import { useHosted, viewsOf } from "./host";

interface Props {
  readonly chosen: Chosen;
  readonly onChoose: (chosen: Chosen) => void;
  readonly rail?: boolean;
}

export default function SidePluginViews({ chosen, onChoose, rail = false }: Props) {
  const views = viewsOf(useHosted().plugins);
  if (views.length === 0) return null;
  return (
    <div className={rail ? "contents" : "shrink-0 px-2.5 pt-1.5"}>
      {views.map(({ plugin, item }) => {
        const on =
          chosen.named === "plugin" && chosen.plugin === plugin.id && chosen.view === item.id;
        const open = () => onChoose({ named: "plugin", plugin: plugin.id, view: item.id });
        const said = `${item.title} · ${plugin.name}`;
        return rail ? (
          <button
            key={`${plugin.id}:${item.id}`}
            type="button"
            onClick={open}
            aria-label={said}
            aria-current={on ? "page" : undefined}
            title={said}
            className={`grid size-9 shrink-0 place-items-center rounded-[10px] transition-colors duration-150 hover:bg-hover ${
              on ? "bg-active text-accent" : "text-soft hover:text-ink"
            }`}
          >
            <Glyph name={item.icon} />
          </button>
        ) : (
          <button
            key={`${plugin.id}:${item.id}`}
            type="button"
            onClick={open}
            aria-current={on ? "page" : undefined}
            title={said}
            className={`flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[12.5px] font-semibold transition-colors duration-150 hover:bg-hover hover:text-ink ${
              on ? "bg-active text-ink" : "text-faint"
            }`}
          >
            <Glyph name={item.icon} />
            {item.title}
          </button>
        );
      })}
    </div>
  );
}
