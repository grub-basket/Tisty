import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

export default function KeepingMenu({ onOpen }: { readonly onOpen: () => void }) {
  const now = useRef(onOpen);
  now.current = onOpen;
  useEffect(() => {
    let drop: (() => void) | undefined;
    let gone = false;
    listen("keeping", () => now.current())
      .then((off) => {
        if (gone) off();
        else drop = off;
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      drop?.();
    };
  }, []);
  return null;
}
