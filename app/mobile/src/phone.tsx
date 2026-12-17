import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { call, type List, type Refusal, refusalOf, type Standing } from "./bridge";

export type Toast = { readonly text: string; readonly undo?: () => void };

export type Synced = "came" | "nothing" | null;

export interface Phone {
  readonly standing: Standing | null;
  readonly offline: boolean;
  readonly syncing: boolean;
  readonly synced: Synced;
  readonly trouble: Refusal | null;
  readonly needs: string | null;
  readonly turn: number;
  readonly toast: Toast | null;
  readonly lists: readonly List[];
  readonly remember: (lists: readonly List[]) => void;
  readonly sync: () => Promise<void>;
  readonly wrote: () => void;
  readonly tell: (toast: Toast | null) => void;
  readonly reload: () => Promise<Standing>;
}

const Context = createContext<Phone | null>(null);

export const usePhone = (): Phone => {
  const phone = useContext(Context);
  if (!phone) throw new Error("usePhone outside PhoneProvider");
  return phone;
};

const SYNC_AFTER_WRITE = 1500;
const TOAST_FOR = 5000;

const UNREACHED = new Set(["offline", "cloudNotNow"]);
const NEEDS = "syncNeeds";

// Reminders come with the shell's reminders; until then a write goes on without them.
const booked = () => void call("reminders_book", {}).catch(() => undefined);

const online = (): boolean => typeof navigator === "undefined" || navigator.onLine !== false;

export const PhoneProvider = ({ children }: { children: ReactNode }) => {
  const [standing, setStanding] = useState<Standing | null>(null);
  const [offline, setOffline] = useState(!online());
  const [syncing, setSyncing] = useState(false);
  const [synced, setSynced] = useState<Synced>(null);
  const [trouble, setTrouble] = useState<Refusal | null>(null);
  const [needs, setNeeds] = useState<string | null>(null);
  const [turn, setTurn] = useState(0);
  const [toast, setToast] = useState<Toast | null>(null);
  const [lists, remember] = useState<readonly List[]>([]);
  const busy = useRef(false);
  const soon = useRef<ReturnType<typeof setTimeout>>(undefined);
  const fades = useRef<ReturnType<typeof setTimeout>>(undefined);

  const reload = useCallback(async () => {
    const one = await call("phone_standing", {});
    setStanding(one);
    return one;
  }, []);

  const sync = useCallback(async () => {
    if (busy.current) return;
    if (!online()) {
      setOffline(true);
      return;
    }
    busy.current = true;
    setSyncing(true);
    try {
      const settled = await call("phone_round", {});
      const stuck = settled.refused ?? null;
      setOffline(settled.deferred?.reason === "offline" || UNREACHED.has(stuck?.code ?? ""));
      setNeeds(stuck?.code === NEEDS ? (stuck.name ?? "") : null);
      setTrouble(stuck && !UNREACHED.has(stuck.code) && stuck.code !== NEEDS ? stuck : null);
      setSynced(settled.carried === "same" || settled.carried === "none" ? "nothing" : "came");
      setTurn((one) => one + 1);
      booked();
    } catch (thrown) {
      const refusal = refusalOf(thrown);
      if (UNREACHED.has(refusal.code)) setOffline(true);
      else if (refusal.code === NEEDS) setNeeds(refusal.name ?? "");
      else setTrouble(refusal);
    } finally {
      busy.current = false;
      setSyncing(false);
      await reload().catch(() => undefined);
    }
  }, [reload]);

  const wrote = useCallback(() => {
    booked();
    void reload().catch(() => undefined);
    clearTimeout(soon.current);
    soon.current = setTimeout(() => void sync(), SYNC_AFTER_WRITE);
  }, [reload, sync]);

  const tell = useCallback((one: Toast | null) => {
    clearTimeout(fades.current);
    setToast(one);
    if (one) fades.current = setTimeout(() => setToast(null), TOAST_FOR);
  }, []);

  useEffect(() => {
    const back = () => {
      setOffline(false);
      void sync();
    };
    const gone = () => setOffline(true);
    const shown = () => {
      if (document.visibilityState === "visible") void sync();
    };
    window.addEventListener("online", back);
    window.addEventListener("offline", gone);
    document.addEventListener("visibilitychange", shown);
    return () => {
      window.removeEventListener("online", back);
      window.removeEventListener("offline", gone);
      document.removeEventListener("visibilitychange", shown);
      clearTimeout(soon.current);
      clearTimeout(fades.current);
    };
  }, [sync]);

  const phone = useMemo<Phone>(
    () => ({
      standing,
      offline,
      syncing,
      synced,
      trouble,
      needs,
      turn,
      toast,
      lists,
      remember,
      sync,
      wrote,
      tell,
      reload,
    }),
    [
      standing,
      offline,
      syncing,
      synced,
      trouble,
      needs,
      turn,
      toast,
      lists,
      sync,
      wrote,
      tell,
      reload,
    ],
  );
  return <Context.Provider value={phone}>{children}</Context.Provider>;
};
