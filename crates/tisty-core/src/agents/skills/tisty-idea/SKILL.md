---
name: tisty-idea
description: 'Use only when the person explicitly asks to save an idea; never on your own, nor for a thought said in passing, nor for something to do (that is a task). Examples: "save this idea", "jot this idea down", «guarda esta idea», «anota esta idea».'
---

# Tisty idea

Saves an idea the person asked you to keep as one sticky note on Tisty's Ideas sheet: a short name that brings it back, and at most a few words after it.
An idea carries no context yet: the sheet holds only what makes them remember it. What was said around it stays off the sheet, and it is the person who decides whether it is kept apart.

## Read the conversation first

Before any write, read the whole conversation, not only its last message: the name is often a phrase they let drop early.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Keep the person's own words: the name is made of words they said, never of a summary of yours.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When you cannot tell which idea they mean, ask one question; never guess. The name itself needs no question: write it and say it, so they can change it.
- Leave out everything else: the problem, for whom, the steps, the figures, the doubts. None of it goes on the sheet.
- You are done when the person, reading the note in a month, knows at once which idea it was.

What to look for, for an idea:

| Look for | Keep it as | It is not the idea when |
| :-- | :-- | :-- |
| The name they gave it, or the phrase of theirs that sticks | The note: two to six words that call it up | It explains instead of naming, or it opens with the kind of thing it is and for whom («Curso de…», «Junta de…», «Taller…», «App para…», «Idea: …») |
| The few words that say what it is about | After the name and a colon, only when the name alone would not bring it back | It is a sentence with a subject and a verb |
| Several ideas they asked you to keep | One note each | They are parts of one idea |
| Figures, cases, names, doubts, a first step | Nowhere on the sheet: step 4 names them and offers to keep them apart | Nothing was said around the idea: then nothing is offered |

This is an idea, and this is not:

| An idea | Not an idea, and why |
| :-- | :-- |
| «Ayuda al barrio: arreglemos tu bici» | «Curso de arreglo de bicicletas para mi barrio»: it describes a course, it names nothing |
| «Pedalear juntos» | «Junta de aficionados a las bicicletas: pedalear juntos»: it puts the idea under its kind, and the phrase that brings it back was left after the colon |
| «Despensa a la vista» | «Una app para saber qué hay en la despensa sin abrirla, escaneando códigos»: a summary |
| «Cobrar sin perseguir: recordatorios por WhatsApp» | «Idea: mejorar los cobros»: a label that would fit any idea |

## Steps

1. **Find the sheet.** `doc: "Ideas"` always names it, whatever its title. With no sheet yet, the first idea you jot at step 3 makes it.
2. **See whether it already lives somewhere.** `workspace_search` its subject; it covers the archive too when `scope` is left out.
   - Already on the sheet: jot nothing; say so.
   - Its subject has a definition («X: definición»): there it is context, so it goes whole. Read its «Notas» and «Preguntas abiertas» first.
     - Each fact is one dated line under «Notas», a sentence, in the form its lines have (`doc_edit`, `mode: "append"`, `under: "Notas"`; with no such heading yet, it goes in with the line).
     - If «Notas» already holds five lines → the fact rewrites the line on the same matter, or is a sentence in the section it belongs to (`mode: "patch"`). Never a sixth.
     - If the person voiced a doubt the definition does not ask yet → a box under «Preguntas abiertas», in their words. Nothing else becomes a box.
   - Its subject has a document: append it there as a sticky note of its own (template C).
   - In those cases nothing goes on the sheet: say where it went and why, that «help me define this» goes on with it, and stop.
3. **Jot it.** One `doc_edit` (`doc: "Ideas"`, `mode: "append"`): one list item per idea, plain (template A). 140 characters at most: Tisty refuses a longer one. Under 80 as a rule, so it reads at a glance.
4. **Tell the person** the note as you wrote it, so they can change the name, and the Ideas sheet by the `link_for_the_person` step 3's answer brought: no read is needed for it.
   - If something was said around the idea → name in one line what stays out of the sheet, say that it lives only in this chat, and ask once whether to keep it: «Las cifras y lo del papá del Nico no van en la hoja y hoy quedan solo en este chat. ¿Te los guardo en un documento "Idea: …"?» Their no, or no answer, is the end of it.
   - Say what comes next: «help me define this» defines it (`tisty-define`), «let's build it» builds it (`tisty-task`).
5. **Only on their yes, or when they ask to keep the detail too,** give it a document (template B): `workspace_read` the sheet (`doc`) for the date, minute and colour the note got, then `doc_create` «Idea: its name» (`body`, the title its `#` line) in the folder of its subject (ask when none fits, and make it with `doc_organize`, `action: "create_folder"`, once they agree).

## What it leaves

### A. On the Ideas sheet

One plain item per idea. Tisty dates it and gives it its colour; you write no heading, no `[!IDEA]` line, no pen, no link, no second line and no list under it.

```markdown
- <Name>
- <Name>: <a few words on what it is about>
```

### B. The document «Idea: <name>», only when asked

It holds what they said around the idea, as they said it, and nothing else. These are the Spanish headings and labels. In English: The gist, For whom, A first step they named, What they weighed, Open questions.

```markdown
---
tags: [<the project's one tag; with none, no `tags:` line>]
design: own/papel/petroleo/tinta/atkinson
---
# Idea: <name>

> [!IDEA] <YYYY-MM-DD HH:MM> · <colour>
> <The note, as it is on the sheet.>

## Lo esencial

<Two to four short paragraphs, each two or three sentences on one line. Their two or three defining phrases marked ==like this==, and no more.>

- **Para quién:** <…>
- **Un primer paso que nombró:** <…>
- **Lo que sopesó:** <the figures, a case, the names, each as they gave it: «25 lucas en el extractor y el chequeador de cadena».>

## Preguntas abiertas

- [ ] <One question per box, in their words, the one that blocks most first>
```

The `tags:` block is the first thing in `body`, before the title; it is the tag the definition and the tasks will carry. A part with nothing to hold is left out. It is a page of plain paragraphs: the note is its only box, with no table, fold or other callout. The colour is one of `pink`, `coral`, `orange`, `yellow`, `lime`, `green`, `teal`, `cyan`, `blue`, `lavender`, `violet`, `magenta`.

**The design.** `design:` is how the document looks, written once, when it is made. One that another document of the project (its folder or its tag) already carries is copied as it is; with none, `own/papel/petroleo/tinta/atkinson`. The person may ask for colors and a font of their own, and you may choose them when the document reads better: `own/<sheet>/<headings>/<text>/<font>`, with the names `workspace_help` (`kind: "markdown"`, `topic: "properties"`) gives; quiet, never at random. No other name, and a document that has a design keeps it.

### C. A sticky note in a document that already covers the subject

Appended alone, in its own paragraph, dated with the minute you write it:

```markdown
> [!IDEA] <YYYY-MM-DD HH:MM> · <colour> · right
> <Name>: <a few words on what it is about>
```

## A short example

The person, after a long talk about the bikes rusting in the neighbours' yards, the 25 lucas the tools cost, and whether Nico's father would teach: «Guarda la idea de la bici. Sería algo como ayudar al barrio, que la gente traiga su bici y la arreglemos juntos.»

```markdown
- Ayuda al barrio: arreglemos tu bici
```

Then: «Anoté "Ayuda al barrio: arreglemos tu bici" en [Ideas](tisty://doc?id=…); cámbiale el nombre si quieres. Las 25 lucas y lo del papá del Nico no van en la hoja y hoy quedan solo en este chat. ¿Te los guardo en un documento "Idea: Ayuda al barrio"?» On «sí», step 5; on «no», nothing more is written.

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The catalogue entry.** The note says what kind of thing it is and for whom, and the phrase that sticks comes last or not at all. The tell: its first word is «curso», «junta», «taller», «app» or «idea», or it has «de … para …» in it.

## Never

- Jot an idea nobody asked you to keep.
- Start the «Idea: …» document, a task or a definition on your own: each is the person's next word.
- Leave the idea in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
