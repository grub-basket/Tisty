# Translate Tisty

Tisty speaks English, Spanish and French. You can teach it your language, and you do not need to know how to program.

Every text Tisty shows lives in plain files, in one folder per language. Translating is copying the English folder and writing your language inside it.

You can do all of it in your browser, with GitHub's web editor. You do not need to install anything.

## In short

| | |
| :-- | :-- |
| **What you need** | A free GitHub account and a browser |
| **What you copy** | The folder `locales/en`, as `locales/` and your language's code |
| **What you change first** | The language's name, in `meta.json` |
| **What you leave as it is** | The names on the left, and anything in double braces such as `{{name}}` |
| **If you leave a line in English** | Tisty shows it in English until someone translates it |
| **How you send it** | A pull request: GitHub's form for proposing a change |

## The folder

The [`locales`](https://github.com/rgdevment/Tisty/tree/main/locales) folder has one folder per language: `en` for English, `es` for Spanish and `fr` for French. Each one holds:

| File | What it holds |
| :-- | :-- |
| `meta.json` | The language's name, as Settings shows it. |
| `app/` | Every text in the window: buttons, menus, settings and notices. |
| `shell/` | Everything else: the notices Tisty writes for you, the computer's own menus, and the words the capture bar understands, such as «tomorrow», «every monday» or «at 9». |

You do not need to translate everything at once. What you leave in English stays in English, and Tisty keeps working.

## What a file looks like

A file is a list of lines like this one:

```json
"today": "Today",
"search": "Search",
```

On the left, between quotes, is the name Tisty uses to find the text. Leave it as it is.

On the right, between quotes, is the text a person reads. That is the part you translate.

In German, those two lines become:

```json
"today": "Heute",
"search": "Suchen",
```

### Five rules

- **Keep the quotes, the colons and the commas.** If one goes missing, the file stops working.
- **Leave anything in double braces as it is.** In `"Hello, {{name}}"`, Tisty puts a name where `{{name}}` is. Move it where your language needs it, but do not translate it or remove it.
- **Keep `\n` as it is.** It starts a new line.
- **Plurals have one line per form.** `items_one` is for one, `items_other` for several. If your language has more forms, add `items_few` or `items_many` beside them.
- **Use `\"` for quotes inside a text,** or use your language's own quotes, such as « ».

The capture bar's words, in `shell/nl.json`, are one text per field.
Several ways to say the same thing go in that same text, separated by commas, the usual word first. For example, in Spanish, this accepts the word with and without the accent:

```json
"wednesday": "miércoles, miercoles",
```

Write them in lowercase.

## Step by step, in your browser

### 1. Make your copy of Tisty

1. Sign in on [github.com](https://github.com). If you do not have an account, create one. It is free.
2. Open [Tisty on GitHub](https://github.com/rgdevment/Tisty) and choose **Fork**, at the top right.
3. Choose **Create fork**. It is your copy, and it changes nothing in Tisty.

### 2. Open the web editor

1. On your copy, press the `.` key. GitHub's web editor opens, with the files on the left.
2. Open the `locales` folder.

### 3. Copy the English folder

1. Right-click the `en` folder and choose **Copy**.
2. Right-click the `locales` folder and choose **Paste**. A folder called `en copy` appears.
3. Right-click `en copy`, choose **Rename** and write your language's code.

| Language | Folder |
| :-- | :-- |
| German | `de` |
| Portuguese | `pt` |
| Portuguese from Brazil | `pt-BR` |
| Spanish from Chile | `es-CL` |

If you do not know your language's code, look it up as «ISO 639» with your language's name.

A regional variant, such as `es-CL`, only needs what differs from `es`.
Every file must still be there. But a file you do not change can hold only `{}` inside.

### 4. Translate

1. Open `meta.json` and write your language's name as its speakers write it: `{ "name": "Deutsch" }`.
2. Open the files in `app` and `shell`, and translate the text on the right of each line.

What you write stays in this browser until step 5. You do not need to finish: you can send what you have and go on another day.

### 5. Send your changes to your copy

1. On the left, choose **Source Control**, the icon with three dots joined by lines.
2. In the message box, write a line like this, in English: `feat(i18n): translate Tisty into German`. Tisty only takes that shape: a type, a colon and what changed.
3. Choose **Commit & Push**.

If the line ends up with another shape, say so in the pull request. A maintainer fixes it.

### 6. Open the pull request

1. Go back to your copy on github.com and choose **Contribute › Open pull request**.
2. In the title, write the same line as before.
3. The box below comes with headings. Under **What it changes**, say what you translated and what you left in English. Under **How it was tested**, say whether you saw it in Tisty.
4. Leave **Allow edits by maintainers** ticked. That way, a maintainer can fix a small detail without asking you.
5. Choose **Create pull request**.

### 7. Sign the CLA the first time

The first time, a bot asks you to sign the CLA, the agreement that lets your work into Tisty. Reply on the pull request with this exact line:

```text
I have read the CLA Document and I hereby sign the CLA
```

You only do it once. What it means is in [CONTRIBUTING](https://github.com/rgdevment/Tisty/blob/main/CONTRIBUTING.md#the-cla).

## If the checks find something

When you open the pull request, GitHub checks your folder.
On your first pull request, the checks may wait until a maintainer lets them run. That is normal.
If something is missing or extra, the check tells you in plain words, with the file and the line. For example:
- A missing file.
- A name on the left that English does not have.
- A `{{name}}` that went missing.

To fix it:

1. Open your copy in the web editor again, with the `.` key.
2. Fix the line, and send it as in step 5.

The pull request picks up the change by itself.

## Seeing it in Tisty

Your files go inside Tisty when it is built. So you cannot see them in the Tisty you installed.

- **If you do not program:** say so in the pull request. A maintainer builds it and tells you what they saw.
- **If you program:** [CONTRIBUTING](https://github.com/rgdevment/Tisty/blob/main/CONTRIBUTING.md#translations) says how to build it and see it.

Once it is built, your language shows in **Settings › Look and window › Language**, with the name you wrote in `meta.json`.

## What stays in English and Spanish

The help pages, like this one, and the guide inside the app are in English and Spanish only for now. In any other language, the guide comes in English.

## Questions

Two forms, which you can fill in in English or Spanish:

- [New translation](https://github.com/rgdevment/Tisty/issues/new?template=translation_new.yml): say which language you are starting, so nobody does it twice, or ask for help with GitHub. It is optional: you can open the pull request straight away.
- [Translation fix](https://github.com/rgdevment/Tisty/issues/new?template=translation_fix.yml): a text that reads wrong in a language Tisty already has, if you would rather point it out than change it yourself.

If you take part, you follow the [Code of Conduct](https://github.com/rgdevment/Tisty/blob/main/CODE_OF_CONDUCT.md).
