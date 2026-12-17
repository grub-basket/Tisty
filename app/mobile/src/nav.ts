import { useCallback, useEffect, useState } from "react";

export type Tab = "tasks" | "docs" | "settings";

export type Route =
  | { readonly at: "today" }
  | { readonly at: "lists" }
  | { readonly at: "task"; readonly id: string; readonly from: "today" | "lists" }
  | { readonly at: "docs" }
  | { readonly at: "doc"; readonly id: string }
  | { readonly at: "settings" };

const HOME: Route = { at: "today" };

export const tabOf = (route: Route): Tab => {
  if (route.at === "docs" || route.at === "doc") return "docs";
  if (route.at === "settings") return "settings";
  return "tasks";
};

const isRoute = (one: unknown): one is Route =>
  Boolean(one) && typeof one === "object" && typeof (one as Route).at === "string";

const current = (): Route => (isRoute(history.state) ? history.state : HOME);

export interface Nav {
  readonly route: Route;
  readonly open: (route: Route) => void;
  readonly switchTo: (route: Route) => void;
  readonly back: () => void;
}

// Android's back button walks the webview's history, so every screen opened is a step in it.
export const useNav = (): Nav => {
  const [route, setRoute] = useState<Route>(current);
  useEffect(() => {
    if (!isRoute(history.state)) history.replaceState(HOME, "");
    const moved = () => setRoute(current());
    window.addEventListener("popstate", moved);
    return () => window.removeEventListener("popstate", moved);
  }, []);
  const open = useCallback((next: Route) => {
    history.pushState(next, "");
    setRoute(next);
  }, []);
  const switchTo = useCallback((next: Route) => {
    history.replaceState(next, "");
    setRoute(next);
  }, []);
  const back = useCallback(() => history.back(), []);
  return { route, open, switchTo, back };
};
