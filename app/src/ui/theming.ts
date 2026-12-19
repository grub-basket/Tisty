export const darkNow = () => document.documentElement.getAttribute("data-theme") === "dark";

/** Calls `retheme` each time the window turns light or dark, or wears another plugin's theme, until the returned stop is called. */
export const followTheme = (retheme: () => void): (() => void) => {
  const watching = new MutationObserver(retheme);
  watching.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme", "data-plugin-theme"],
  });
  return () => watching.disconnect();
};
