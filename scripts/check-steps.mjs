export const steps = ({ quick, bash }) => [
  ["the Rust is formatted", "cargo", ["fmt", "--all", "--check"]],
  ["clippy has nothing to say", "cargo", ["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]],
  ["advisories and licences", "cargo", ["deny", "check"]],
  ["the window is linted", "npm", ["run", "lint"], "app"],
  ["the window builds", "npm", ["run", "build"], "app"],
  ["each window reaches only its own code", "node", ["scripts/windows-apart.mjs"], "app"],
  ["the count of calls to the core does what its tests say", "node", ["--test", "scripts/layers-apart.test.mjs"], "app"],
  ["only app/src/api/ calls the core", "node", ["scripts/layers-apart.mjs"], "app"],
  ["the count of what the official plugins reach does what its tests say", "node", ["--test", "scripts/plugins-apart.test.mjs"], "app"],
  ["the official plugins reach the core through app/src/api/", "node", ["scripts/plugins-apart.mjs"], "app"],
  ["the Agents parity harness does what its tests say", "node", ["--test", "scripts/agents-parity.test.mjs"], "app"],
  ["the Agents parity list names every agents suite in the window", "node", ["scripts/agents-parity.mjs", "--check"], "app"],
  ["the light viewer stays light, with no React, and the app has no Solid", "node", ["scripts/light-viewer.mjs"], "app"],
  ["the documents are linted", "npm", ["run", "lint:md"]],
  ["the house rules hold", bash, ["scripts/rules.sh"]],
  ["the notices match the lockfiles", "node", ["scripts/third-party.mjs"]],
  ["the notices did not move", "git", ["diff", "--exit-code", "--", "THIRD-PARTY-LICENSES.md", "THIRD-PARTY-BUNDLED.md"]],
  ...(quick
    ? []
    : [
        ["the Rust tests pass", "cargo", ["nextest", "run", "--workspace", "--no-tests=pass"]],
        ["the window tests pass", "npm", ["test"], "app"],
        ["the light viewer's tests pass", "npm", ["test", "-w", "tisty-light-viewer"], "app"],
      ]),
];
