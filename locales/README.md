# Tisty's languages

Every text Tisty shows lives here, in one folder per language. You can
translate Tisty without writing code. All you need is a GitHub account.

```text
locales/
  en/                 English, the reference
    meta.json         the language's name
    app/*.json        what the window says: buttons, menus, settings
    shell/*.json      what Tisty writes outside the window and what the
                      tisty command says, with the capture bar's words
  es/                 Spanish
  fr/                 French
  es-CL/              (example) Spanish from Chile, only what differs from es
```

## Three ways, the same pull request

Choose the one that suits you. Any of them is fine, and all three end in the
same pull request, checked the same way.

| Way | What you need | Good for |
| :-- | :-- | :-- |
| [A pull request on GitHub](../CONTRIBUTING.md#translations) | git, as for any change | Anyone who already works with git |
| [github.dev](#in-the-browser-with-githubdev) | A browser | Translating without installing anything |
| [`npm run translate`](#on-your-computer-with-npm-run-translate) | A clone, Node.js and any editor | Seeing mistakes as you save |

The first time, a bot asks you to sign the [CLA](../CONTRIBUTING.md#the-cla)
on the pull request, with a comment. You only do it once.

## A GitHub account

If you already have one, skip this.

1. Open [github.com/signup](https://github.com/signup).
2. Write your email, a password and a username. The username is public: it
   shows on your pull request.
3. GitHub sends a code to your email. Write it on the page.
4. Choose the free plan if GitHub asks. Translating costs nothing.

## Add a language

1. Copy the `en/` folder and name the copy with the language's code: `de`,
   `pt`, `it`. A region is fine too: `pt-BR`, `es-CL`, `zh-Hant`.
2. In `meta.json`, write the language's name as its speakers write it:
   `{ "name": "Deutsch" }`.
3. Translate the texts on the right of each line, as much as you want.

Tisty builds every folder in when it compiles: nothing else needs to change,
and Settings lists the language under its name.

## In the browser, with github.dev

github.dev is GitHub's editor, in the browser. Nothing to install.

1. Sign in on GitHub, open [Tisty](https://github.com/rgdevment/Tisty) and
   choose **Fork**, then **Create fork**. It is your copy, and it changes
   nothing in Tisty.
2. On your copy, press the `.` key. The editor opens, with the files on the
   left.
3. Create your folder as in [Add a language](#add-a-language): right-click
   `en`, **Copy**, right-click `locales`, **Paste**, then rename `en copy` to
   your code. If the folder already exists, open it and go on.
4. Translate, and save each file.
5. Choose the branch name at the bottom left, then **Create new branch**, and
   name it after your language, such as `translate-de`.
6. In **Source Control**, on the left, write a line like
   `feat(i18n): translate Tisty into German` and choose **Commit & Push**.
7. Back on your copy on github.com, choose your branch, then
   **Contribute › Open pull request**.

[Translate Tisty](../docs/help/Translate-Tisty.md) walks through it in more
detail, for anyone new to git.

## On your computer, with npm run translate

In a clone of Tisty, with [Node.js](https://nodejs.org) installed:

```sh
npm run translate -- de
```

It creates `locales/de/` with every file English has, and a `meta.json` ready
for the language's name. A regional code, such as `es-CL`, gets files holding
`{}`, so everything falls back to `es` until you add what differs. If the
folder already exists, it changes nothing in it.

Then it stays open and checks the folder each time you save, in any editor:
a broken `{{name}}` or a missing comma shows with the file and the line. Stop
it with Ctrl+C. When you are done, commit on a branch and open the pull request
as usual.

## The rules

- **The names on the left stay as they are.** `"today": "Today"` becomes
  `"today": "Aujourd'hui"`.
- **Anything in double braces stays as it is.** In `"Hello, {{name}}"`, Tisty
  puts a name where `{{name}}` is. Move it where your language needs it, but
  do not translate it or remove it.
- **Keep `\n` as it is.** It starts a new line.
- **Plurals have one line per form.** `items_one` is for one, `items_other`
  for several. If your language has more forms, add `items_few` or
  `items_many` beside them.
- **What you do not translate falls back.** A missing line in `es-CL` comes
  from `es`, and one missing there comes from `en`.
- **Every file in `en/` must exist in your folder, and no other.** A missing
  or extra file stops the build. A regional variant can leave a file it does
  not change as `{}`, and it inherits that file from its base language.

## Check it

You do not need to run anything. When you open the pull request, CI checks
the folder and says in plain words what is missing or extra, with the file and
the line. If you prefer to check before, `npm run locales` does the same and
says how much of each file is translated, and `npm run translate -- <code>`
does it on every save.

## What stays in English and Spanish

The help pages in `docs/help` and the guide inside the app are in English and
Spanish only for now.

The step-by-step guide for people who have never used git is
[Translate Tisty](../docs/help/Translate-Tisty.md). The rest is in
[CONTRIBUTING](../CONTRIBUTING.md#translations). How the build reads these
files is in [crates/tisty-locales](../crates/tisty-locales/README.md), for
anyone technical.
