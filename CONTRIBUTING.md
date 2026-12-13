# Contributing to Tisty

Bug reports, feature discussions and pull requests are all welcome. Everyone
taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Before you write code

**Open an issue first for anything beyond a bug fix.** Tisty is deliberately
minimal and has an explicit list of things it does not do for now — task
collaboration, kanban boards, time tracking, databases with typed properties, AI
in the critical path. A pull request that adds one of those without an issue
agreed first will be declined no matter how well it is written, and that is a
waste of your evening. Asking first costs nothing.

## The CLA

Tisty is released under the AGPL-3.0 **and** offered under separate
[commercial terms](docs/COMMERCIAL.md) to organisations that cannot comply
with it. Because of that dual model, every contributor signs the
[CLA](CLA.md) before their code can be merged. Offering commercial terms
requires the right to license the whole codebase that way, and that right has
to come from each author explicitly.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a Pull Request, a bot asks you to sign. Reply on that
Pull Request with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

That is it — every later Pull Request from the same account is covered, and so
is anything you sent before signing. If a later version of the CLA needs a new
signature, the bot asks again on your next Pull Request, and the same comment
signs it.

**Code in an issue or in a review suggestion counts too.** The bot only watches
Pull Requests, so those routes reach the codebase without passing it. If you
have not signed, keep such snippets to a description of the fix rather than the
patch itself, and a maintainer will write it.

**Other people's work keeps its credit.** If what you send includes something
you did not write, or something a tool reproduced from someone else's work, the
CLA asks you to say what it is and under what licence, and its notices stay
with it.

**Tools are welcome; the author answers for the result.** Write with whatever
helps you: section 4 of the CLA puts the responsibility for what you submit on
you. Commits still carry no trailers, so if a tool adds one, drop it before you
push.

**In return, the project commits that:**

- The community edition stays available under the AGPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

If you would rather not sign, you can still use Tisty, report bugs, request
features, discuss design, package it for your distribution, write plugins, and
fork the project under the AGPL-3.0. Only merging code into this repository
requires the agreement.

## Development setup

You need, on macOS or Windows:

- Rust 1.97 or newer through `rustup`, which reads `rust-toolchain.toml`
- `cargo-nextest` and `cargo-deny` (`cargo install --locked cargo-nextest cargo-deny`)
- Node 22 or newer, which is what CI runs
- Bash: the hooks and the scripts are Bash, so on Windows that is Git Bash

Working from a fork, add this repository beside it as `upstream`, and start
each branch from its `main`:

```sh
git remote add upstream https://github.com/rgdevment/Tisty.git
git fetch upstream
git switch --no-track -c fix/what-it-fixes upstream/main
```

The window carries the `tisty` binary as a sidecar, and Tauri will not compile
the workspace until that binary is in place, so the first step builds it and
copies it there — and again whenever you change that binary or the MCP server:

```sh
bash scripts/sidecar.sh
cargo build
cargo nextest run --workspace   # or: cargo test
```

Before opening a pull request, run what CI runs, once the sidecar is in place.
`npm run check` does all of it in one go, stopping at the first thing that
fails; `npm run check:quick` leaves the tests to CI. Step by step, it is:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo deny check
```

and, for the window and the documents:

```sh
npm ci && npm run lint:md
npm run lint --workspace app && npm run build --workspace app && npm test --workspace app
node app/scripts/windows-apart.mjs && node app/scripts/light-viewer.mjs   # after the build
npm test --workspace tisty-light-viewer
npm run notices   # must leave THIRD-PARTY-*.md unchanged
bash scripts/rules.sh
```

`npm run notices` rewrites the third-party notices from the lockfiles. CI runs
it on every pull request and fails if anything moved, so a dependency you add or
bump comes with the notices it changes. The commits are the one thing
`npm run check` leaves out: `bash scripts/commits.sh upstream/main..HEAD` weighs
the ones on your branch, or `origin/main..HEAD` when you work without a fork.

CI runs the test suite on Windows and macOS. Path separators, line
endings, case sensitivity and file locking only diverge at runtime, so a green
build on one platform proves very little.

The SonarCloud analysis needs a token that a pull request from a fork, or one
Dependabot opens, is never given. For those the job is skipped and GitHub shows
it as passed; every other check still runs, and the analysis runs on `main`
once the change is merged, which is where a finding is read.

**Opening the pull request.** Push the branch to your fork, which it does not
track yet (`git push -u origin fix/what-it-fixes`), and open the pull request
against this repository's `main`. Say what changes for the person using Tisty,
how you checked it and on which system, and what you could not check: if you
have only Windows or only macOS, say so, and CI covers the other.

When you open the pull request, leave **Allow edits by maintainers** ticked so
a maintainer can add a test or tidy small details with a new commit on top,
without rewriting your commits or touching your authorship, sparing you
another round over minor things.

The checks of a pull request from a fork wait for a maintainer to start them,
after every push, so they show as waiting until then. A pull request that
changes `.github/`, `scripts/`, `app/scripts/` or a `package.json` or
`package-lock.json` also waits for a maintainer to read those files and label it
`ci: read`, again after every push. No pull request runs mutation testing: the
whole code goes through it on Mondays and Thursdays, and the score the README
shows is the one the crates and the window come to.

Building an **installer** needs nothing more than `npm run tauri build`, inside
`app/`: it builds the sidecar itself first, in release (`bash
scripts/sidecar.sh release`), and the updater's signature is made later, in the
release pipeline, over what ships. Syncing straight with Google Drive or
OneDrive needs the project's Google and Microsoft clients, which only the
release pipeline holds, so a build of your own offers neither and makes none of
their requests; WebDAV, folder sync and everything else work the same.

## House style

**Code, identifiers, comments, test names and error messages are in English.**
Conversations and issues can be in Spanish or English.

**The Spanish a person reads is neutral, with «tú».** No voseo and nothing
peninsular: *presiona* for a button, *agregar*, *archivo*, *computadora*.
`scripts/rules.sh` refuses the words `.github/not-this-spanish.txt` lists. The
guide inside the app is left out of it until it is next read and signed for a
release.

**The README stays in English** (`README.md` only), without adding
`README.<lang>.md` files; the Spanish overview lives at
[tisty.app/es](https://www.tisty.app/es/). The application itself is translated
from plain files, as [Translations](#translations) explains.

**Comments default to none.** Write one only for a non-obvious *why* that would
surprise a future reader: a hidden constraint, a workaround, a subtle
invariant. Never to narrate what the code already says, and never to record
history — that is what the commit log is for.

**`tisty-core` produces no terminal output.** No `println!`, no colours, no
reading `stdin`. The MCP server and the GUI are both clients of the same API,
and anything the core prints leaks into the GUI as garbage.

**The `tisty` binary is the assistant's door, nothing more.** The command line
was retired: it answers `tisty mcp`, the commands its agents' hooks use
(`hook`, `hooks`, `run-hook`), `--version` and `--help`, and every other
command says so and sends the person to the window. A feature is done
when the core and the window have it; no command comes back to carry it.

## Translations

You can translate Tisty without writing code, from GitHub's web editor, with
nothing to install. Every text lives in `locales/`, one folder per language,
and [locales/README.md](locales/README.md) explains the files and the rules. If
you have never used git, [Translate Tisty](docs/help/Translate-Tisty.md) walks
you through it in the browser, step by step.

**Starting a language.** Copy `locales/en/` to `locales/<code>/`: `de`, `pt`,
or with a region, such as `es-CL` or `pt-BR`. Write the language's name in its
`meta.json`, then translate as much as you want:

- Leave the names on the left as they are, and anything in double braces, such
  as `{{name}}`: Tisty puts a value there. Keep `\n` too.
- `_one` and `_other` at the end of a name are the forms of a plural; add
  `_few` or `_many` if your language has them.
- What you leave out falls back line by line: `es-CL` to `es`, then to `en`.
- Every file in `en/` must exist in your folder. A regional variant can leave
  one it does not change as `{}`.

Tisty builds every folder in when it compiles, and Settings › *Look and
window* lists the language under its name. Nothing else needs to change.

**Checking it.** CI checks the folder on every pull request and says in plain
words what is missing or extra, with the file and the line. `npm run locales`
does the same before you push, if you want it, and says how much is
translated. `npm run translate -- <code>` creates the folder from `en/` if it
is not there yet, and checks it again every time you save.

**Trying it.** Seeing your language in the window needs the
[development setup](#development-setup). Once the sidecar is in place,
`npm ci` at the root and then `npm run tauri dev` inside `app/` open Tisty
with your files; choose your language in Settings. If you would rather not set
that up, say so in the pull request and a maintainer tries it for you.

**What stays in English and Spanish.** The help pages in `docs/help` and the
guide inside the app are in English and Spanish only for now.

**Opening the pull request.** One pull request per language is enough. The
commit and its title follow [Commits](#commits), as in
`feat(i18n): translate Tisty into German`. Say what you translated, what you
left out and whether you tried it in the app. The first time, sign the
[CLA](#the-cla) with the comment the bot asks for. A native speaker reviewing
your words is welcome: mention them in the pull request.

## What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction
  files or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose
(`.editorconfig`, `rust-toolchain.toml`, `.config/nextest.toml`, `hooks/`) is
already here.

## The look

The interface keeps one scale, and `src/tests/manners.test.ts` fails the build
when something falls outside it. The point is not the numbers: it is that a
view should not feel like a different application from the one beside it.

**Six type sizes, one role each.** `21` a view title, `13` a task title or
emphasised body, `12.5` body, `11.5` secondary and metadata, `10.5` chips,
pills and the small caps that name a section, `9` the smallest annotation there
is — a day letter, the word under a counter. If a text fits none of them, the
role it was given is wrong, not the scale. A sidebar may sit a role lower on
the scale than the main canvas does: the same list is peripheral in one and the
subject in the other.

**One hand.** An idea on a document shown as notes is written in `--font-hand`,
the handwriting each system already has (Ink Free or Segoe Print, Noteworthy or
Bradley Hand), at `16`: it is not interface text, and the point is that it looks
jotted down. Nothing else uses either.

**Three corners.** `rounded-md` for controls, rows and chips; `rounded-[10px]`
for cards, panels and windows; `rounded-full` for pills.

**Three veils.** `/10` a faint fill, `/40` a soft border, `/70` dimmed text.
Colour itself comes from the tokens in `index.css` and nowhere else — a literal
hex belongs only to somebody else's brand, like a Drive blue or a traffic
light on macOS.

**Type comes from the system**, in three optical sizes: `--font-small` under
12px, `--font-sans` in between, `--font-display` for titles. Segoe UI Variable
and San Francisco both draw small text differently from large, and using one
cut for everything wastes that.

A new value joins the scale only when a role appears that none of the existing
ones covers, and it is added here first — never inside a component.

## Feature flags

A feature that is off is not in the build at all: its code is compiled out of
the backend and dropped from the window's bundle, and a shipped build has no
switch to turn it on at run time.

Every flag lives in [`features.toml`](features.toml), at the root: one
`name = true|false` line under a comment that says what it turns off and why.
That file is the only place its value is written, and anyone can read it in
the source. Both halves read it when they are built:

- **Backend:** each gated crate's `build.rs` calls `tisty_flags::emit()`, and
  the code is gated with `#[cfg(tisty_flag = "relay")]`.
- **Window:** `app/vite.config.ts` turns it into the literal
  `__TISTY_FLAG_RELAY__`, so what it gates falls out of the bundle;
  `app/src/featureFlags.ts` hands it on so tests can mock it.

Turning a flag on is a pull request that changes `features.toml`, and a new
build. To run a build or the tests with one on without editing the file, name
it in `TISTY_FLAGS`, which CI does so relay does not rot while off:

```sh
TISTY_FLAGS=relay cargo nextest run -p tisty-flags -p tisty-core -p tisty-cli -p tisty-gui
cd app && TISTY_FLAGS=relay npm run tauri build
```

**Pick up and Relay** (`relay`) is off because there is no clear rule for when
a task needs relay, and neither git nor the end-of-turn hook is a reliable
signal for it. What stays compiled whatever the flag is what other code needs:
the `relay` table of `config.toml`, the relay events and what the state keeps
of them, the record's format, and the clean-up that retires a record on join
and restore. When it comes back, bring back the paragraphs of `PRIVACY.md` and
the help it changed.

## Tests

The tests worth writing verify design properties, not round trips. Storing a
value and reading it back almost never fails. What fails is the invariant:
that two concurrent edits to different fields both survive, that a late update
cannot resurrect a deleted entity, that replaying the log in any read order
produces the same state.

For the natural language parser, **write the cases before the parser**. It is
the one component that cannot be fixed by eye — fixing "on tuesday" quietly
breaks "by tuesday" otherwise.

## Commits

A commit is one line in English, `type(scope): change`, where the type is one
of `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`,
`chore` or `revert`, and the scope, when it helps, names the part it touches:
`fix(sync):`, `feat(ui):`, `docs:`. Nothing goes under it — no body, no
trailers, no co-authors or sign-offs. The *what* is already in the patch, and
anything else you want to say goes in the pull request. Keep it to 112
characters at most, so the number the squash adds still fits in 120: CI refuses
a longer one, and a commit with lines under it.

**Signing commits (optional).** Signing commits with an SSH, GPG or S/MIME
key is optional on pull requests — GitHub signs the squash commit when it
lands on `main`. If you like your commits to show as **Verified** on your
profile, use a key signature (`-S`), never a `Signed-off-by` or
`Co-authored-by` trailer (commits carry no trailers and nothing under the
subject line).

To sign with the SSH key you already push with, add it to GitHub once more as a
**Signing key** (**Settings → SSH and GPG keys**) and tell git to use it, or
use GPG or S/MIME as described in
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits):

```sh
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
```

Pull requests are squashed, and the squash keeps the pull request's title, so
that title — with the number GitHub adds after it, `(#123)` — is the subject
that reaches `main`, and CI holds it to the same shape and the same length.
Its description is yours: the squash leaves it out of the history.

A branch says the same thing before its first commit: `kind/what`, in lowercase,
where the kind is one of the types above or `hotfix` or `release`, as in
`feat/docs-languages` or `fix/pulldown-cmark-0.13.6`. `scripts/branches.sh`
holds that shape.

`scripts/rules.sh` holds the conventions a person can break in a second: four
lines of comment in a row, a file grown past what anybody reads through, Spanish
where the code should be English, interface text written into the source instead
of the locales, the core printing to a terminal the window inherits, a panic
where the core should answer, a test that spawns the binary without pinning its
language, and the English and Spanish guide drifting apart in shape.
`scripts/commits.sh` holds the shape and the length of a subject, that it links
nowhere outside this repository, and that nothing sits under it; what git writes
for a revert keeps the shape git gave it. Run either whenever you like. They
also run for you: `npm install` or `npm ci`, at the root, points git at the
hooks unless git already has a hooks path of yours, and `--ignore-scripts` skips
it. Without npm it is one line:

```sh
git config core.hooksPath hooks
```

That gives you three. `pre-commit` looks at what is staged, not at the working
tree beside it: the branch's name, `cargo fmt --check` on the crates the commit
touches, biome on the window files it touches, and the conventions that read
the kinds of file it touches — Rust, the window, or, for anything else, all of
them. That is seconds, and between them they are most of what turns CI red.
`commit-msg` weighs the subject while the fix is still an `--amend` rather than
a rebase. `pre-push` weighs the name each branch takes on the remote and the
subjects of everything you are about to send; the conventions ran in
`pre-commit`, though not on what a rebase rewrote, and the Rules workflow runs
them all again on the pull request. When what you send is a tag it also checks
what a release needs, which [RELEASING](docs/RELEASING.md) describes.
Nothing slower goes in any of them: the suite, the build and the markdown lint
are minutes, and they belong to CI.

One of those rules keeps a written record rather than a threshold.
`.github/oversized.txt` holds every file already past the ceiling, and what is
above it only shrinks.

**Those hooks are comfort, not enforcement.** A fresh clone does not have them
until `npm install` runs or somebody sets that, and `--no-verify` walks straight
past all three. What the repository actually requires is what CI refuses, which
is why the workflows run the same two files rather than keeping their own copies
of the rules.

## The contract

`contracts/` is what Tisty and whoever shows a document agree on. If what its
package holds changes, `contracts/VERSION` goes up in the same pull request, and
CI fails otherwise. Whether something counts is not a list of folders: `dist` is
generated, so what counts is whatever changes the files the package publishes,
or the crate's sources. A test or a comment in the YAML that reaches neither
does not count.

On `main`, a new version goes out by itself as the pre-release
`contracts-vX.Y.Z`, and what is out is never replaced, since Folio pins its
hash. A draft is never published. From `1.2.0`, a later minor never breaks an
earlier one, as `versions` in `contracts/documents/envelope.yaml` says, and what
each published version wrote stays frozen in the samples: a later reader has to
open it, and CI refuses a change to it. Nothing has been shared for real yet, so
the major version stays at 1 and CI refuses another; the first real share ends
that check. For every new version, Folio deploys first and Tisty after it.

## Code of Conduct

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).

## Questions?

- **[Issues](https://github.com/rgdevment/Tisty/issues/new/choose)** — For
  questions, ideas and bugs alike; the project keeps no Discussions.
- **Email** — <rgdevment@tisty.app> for sensitive matters.

There are no stupid questions. If you have doubts, ask. We're here to help.
