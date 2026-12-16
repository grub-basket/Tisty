// The accessibility debt engines-a11y.mjs measured on 2026-12-15 (Tisty-029 § 9): each line is told, and fails nothing.
// Take a line off when the run says it is fixed; a new finding goes here only with the finding that holds it.
const CODE_LABEL = "color-contrast (serious)";
const SLASH_MENU = "aria-required-children (critical)";

const bothEngines = (line) => [`Chromium ${line}`, `WebKit ${line}`];

export const DEBT = [
  ...["light", "dark"].flatMap((theme) => [
    ...bothEngines(`axe document ${theme}: ${CODE_LABEL}`),
    ...bothEngines(`axe slashMenu ${theme}: ${SLASH_MENU}`),
  ]),
  // Measured on Linux only: the menu's small labels fall short with that system's fonts.
  `WebKit axe slashMenu light: ${CODE_LABEL}`,
  'Chromium tab: Tab stays in sheet article "ActaPrimer párrafo con palabra", and Escape does not let it go',
  `Chromium tab: behind the sheet's Tab, never reached sheet button "Column menu: a"`,
  `Chromium tab: behind the sheet's Tab, never reached sheet button "Column menu: b"`,
  `Chromium tab: behind the sheet's Tab, never reached sheet button "Row 1 options"`,
  `Chromium tab: behind the sheet's Tab, never reached sheet button "New row"`,
];
