import { lazy, Suspense, useCallback, useEffect, useState } from "react";
import { DocTab, Gear, TasksTab } from "./icons";
import { type Nav, type Route, type Tab, tabOf, useNav } from "./nav";
import { PhoneProvider, usePhone } from "./phone";
import { useReminded } from "./reminded";
import { Docs } from "./screens/Docs";
import { Join } from "./screens/Join";
import { Lists } from "./screens/Lists";
import { Settings } from "./screens/Settings";
import { TaskDetail } from "./screens/TaskDetail";
import { Today } from "./screens/Today";
import { t, type Word } from "./words";

// The reader carries the whole sheet, so it loads when a document is first opened.
const Reading = lazy(() =>
  import("./screens/Reading").then(({ Reading }) => ({ default: Reading })),
);

const TABS: readonly { tab: Tab; word: Word; home: Route; Icon: typeof TasksTab }[] = [
  { tab: "tasks", word: "tasks", home: { at: "today" }, Icon: TasksTab },
  { tab: "docs", word: "docs", home: { at: "docs" }, Icon: DocTab },
  { tab: "settings", word: "keeping", home: { at: "settings" }, Icon: Gear },
];

const Tabs = ({ nav }: { nav: Nav }) => {
  const on = tabOf(nav.route);
  return (
    <nav className="tabs" aria-label={t("mobileSections")}>
      {TABS.map(({ tab, word, home, Icon }) => (
        <button
          type="button"
          key={tab}
          aria-current={on === tab ? "page" : undefined}
          onClick={() => nav.switchTo(home)}
        >
          <Icon size={24} />
          {t(word)}
        </button>
      ))}
    </nav>
  );
};

const Toast = () => {
  const { toast } = usePhone();
  if (!toast) return null;
  return (
    <div role="status" className="toast">
      <span>{toast.text}</span>
      {toast.undo && (
        <button type="button" onClick={toast.undo}>
          {t("undoIt")}
        </button>
      )}
    </div>
  );
};

const Screen = ({ nav }: { nav: Nav }) => {
  const { route } = nav;
  switch (route.at) {
    case "today":
      return <Today nav={nav} />;
    case "lists":
      return <Lists nav={nav} />;
    case "task":
      return <TaskDetail key={route.id} nav={nav} id={route.id} from={route.from} />;
    case "docs":
      return <Docs nav={nav} />;
    case "doc":
      return (
        <Suspense fallback={null}>
          <Reading key={route.id} nav={nav} id={route.id} />
        </Suspense>
      );
    case "settings":
      return <Settings />;
  }
};

const WITH_TABS: readonly Route["at"][] = ["today", "lists", "docs", "settings"];

const Main = () => {
  const phone = usePhone();
  const nav = useNav();
  const { reload, sync } = phone;
  const [opened, setOpened] = useState(false);
  useEffect(() => {
    reload().then(
      (standing) => {
        setOpened(true);
        if (standing.cloud) void sync();
      },
      () => setOpened(true),
    );
  }, [reload, sync]);

  const { open } = nav;
  const remindedOf = useCallback((id: string) => open({ at: "task", id, from: "today" }), [open]);
  useReminded(remindedOf, Boolean(phone.standing?.cloud));

  if (!opened || !phone.standing) return null;
  if (!phone.standing.cloud) return <Join onIn={() => void reload()} />;
  return (
    <div className={`phone${nav.route.at === "settings" ? " settings" : ""}`}>
      <Screen nav={nav} />
      <Toast />
      {WITH_TABS.includes(nav.route.at) && <Tabs nav={nav} />}
    </div>
  );
};

export const App = () => (
  <PhoneProvider>
    <Main />
  </PhoneProvider>
);
