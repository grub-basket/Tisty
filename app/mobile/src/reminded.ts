import { useEffect } from "react";
import { call, inShell } from "./bridge";

// The id a tapped reminder left is taken once; a task gone or closed since leaves nothing to open.
export const useReminded = (open: (id: string) => void, joined: boolean): void => {
  useEffect(() => {
    if (!joined) return;
    let live = true;
    let unheard: (() => void) | undefined;
    const take = async () => {
      const id = await call("reminders_opened", {}).catch(() => null);
      if (!id || !live) return;
      const task = await call("phone_task", { id }).catch(() => null);
      if (live && task?.status === "open") open(id);
    };
    const shown = () => {
      if (document.visibilityState === "visible") void take();
    };
    void take();
    document.addEventListener("visibilitychange", shown);
    if (inShell()) {
      void import("@tauri-apps/api/core")
        .then(({ addPluginListener }) =>
          addPluginListener("tisty-reminders", "opened", () => void take()),
        )
        .then((heard) => {
          unheard = () => void heard.unregister();
          if (!live) unheard();
        })
        .catch(() => undefined);
    }
    return () => {
      live = false;
      document.removeEventListener("visibilitychange", shown);
      unheard?.();
    };
  }, [open, joined]);
};
