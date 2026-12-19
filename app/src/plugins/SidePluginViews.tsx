import type { PluginView } from "tisty-api";
import { pluginViewKey, useHidden } from "../hiding";
import Glyph from "../ui/Glyph";
import type { Chosen } from "../views";
import { type Shown, useHosted, viewsOf } from "./host";

type At = { x: number; y: number };

interface Props {
  readonly chosen: Chosen;
  readonly onChoose: (chosen: Chosen) => void;
  readonly onMenu?: (view: Shown<PluginView>, at: At) => void;
  readonly rail?: boolean;
}

// The menu opens with a right click, the menu key or Shift+F10, as the diary's row does.
const menuOn = (asked: ((at: At) => void) | undefined) =>
  asked && {
    onContextMenu: (e: React.MouseEvent) => {
      e.preventDefault();
      asked({ x: e.clientX, y: e.clientY });
    },
    onKeyDown: (e: React.KeyboardEvent<HTMLElement>) => {
      if (e.key !== "ContextMenu" && !(e.shiftKey && e.key === "F10")) return;
      e.preventDefault();
      const box = e.currentTarget.getBoundingClientRect();
      asked({ x: box.left + 24, y: box.bottom });
    },
  };

export default function SidePluginViews({ chosen, onChoose, onMenu, rail = false }: Props) {
  const hidden = useHidden();
  const views = viewsOf(useHosted().plugins).filter(
    ({ plugin, item }) => !hidden.includes(pluginViewKey(plugin.id, item.id)),
  );
  if (views.length === 0) return null;
  return (
    <div className={rail ? "contents" : "shrink-0 px-2.5 pt-1.5"}>
      {views.map((shown) => {
        const { plugin, item } = shown;
        const menu = menuOn(onMenu && ((at: At) => onMenu(shown, at)));
        const on =
          chosen.named === "plugin" && chosen.plugin === plugin.id && chosen.view === item.id;
        const open = () => onChoose({ named: "plugin", plugin: plugin.id, view: item.id });
        const said = `${item.title} · ${plugin.name}`;
        return rail ? (
          <button
            key={`${plugin.id}:${item.id}`}
            type="button"
            onClick={open}
            {...menu}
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
            {...menu}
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
