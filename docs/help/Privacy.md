# Privacy

Tisty collects nothing. It keeps nothing of yours on a server either.

There is one exception, and it is yours to make: a document you share by link goes, sealed, to [Folio](https://github.com/rgdevment/Folio-by-Tisty), a separate service.

- No account.
- No telemetry.
- No analytics.
- No crash reports.

That is not a promise you have to take on trust — it is a property of the code, which is [public](https://github.com/rgdevment/Tisty). Run a network monitor against it if you like.

This page is a summary. Every detail, including the parts that are not reassuring, is in [PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md), the one place it is kept. The security reasoning is in [SECURITY.md](https://github.com/rgdevment/Tisty/blob/main/SECURITY.md).

![Software out of conviction, not subscription: no account, no subscription, no telemetry, and your files stay on your computer](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/en-10-close.png)

## What is stored

Almost everything lives in one folder on your disk, in formats you can read without Tisty:

- **Tasks and events**: plain-text JSONL, an append-only log.
- **Documents, your diary and the Agents folder**: plain Markdown files. Earlier versions of a document stay on this computer, in its `history` folder.
- **Attachments**: the files themselves, unmodified.

Beside them, on this computer only, Tisty keeps caches it can rebuild, its own log with no text of yours and this machine's signing key. The keys of what you share by link live in the log and travel with your sync and your backups, so whoever reads an unencrypted copy can open those links. A `private/` folder never leaves the machine.

**Nothing on your computer is encrypted at rest**: your operating system's permissions are the protection. What Tisty keeps in a cloud it reaches directly can be encrypted with your phrase ([how it works](Sync-and-Backup#encrypting-your-cloud)).

> [!WARNING]
> **An append-only log does not forget.** If a password ends up in a task, deleting the task removes it from what you see, not from the history underneath, nor from the computers and the cloud it already reached. Keep secrets out, or in `private/`.

[Everything that is stored, and where](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#what-is-stored-and-how).

## Who can reach your data

It depends on where you keep your things:

| You choose | Who else can reach it |
| :-- | :-- |
| **Local only** (the default) | Nobody |
| **A folder your cloud client syncs** | That provider, under their terms |
| **Google Drive, OneDrive or your WebDAV server, connected from Tisty** | That provider or whoever runs that server ([how it works](Sync-and-Backup)) |
| **Any of those three, encrypted with your phrase** | Nobody can read your files without your phrase or one of your computers |
| **A document you share by link, through Folio** | Whoever has the link. Folio holds it sealed and cannot read it |
| **A backup zip, a `.tistyx` parcel or a report for a bug** | Wherever you put it, and whoever you hand it to |
| **An agent you let in** | Whatever service that agent talks to |
| **A task you save to your calendar** | Google, Microsoft or Apple's Calendar, under their terms |
| **A document you share through a plugin instead of Folio** (once plugins can be installed) | The servers that plugin named and you approved, under its terms |

[Each choice in full](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#the-part-that-is-not-everything-stays-local).

## The network requests Tisty makes

**On its own**, Tisty checks whether a newer version exists, saying only which version it runs. Syncing with a cloud you connect, and a document that has a link, add checks of their own. The version check carries nothing of yours; syncing carries your store to the cloud you chose.

**Everything else waits for you**: **Update** (or the download that follows by itself once you turn on **Install updates automatically**), a link's preview, the Markdown guide, the help's pictures, the pictures of a file opened from outside, and sharing by link.

[Each request, what it asks, when and how often](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#the-request-tisty-makes-on-its-own).

## Updates

Tisty looks for a new version in this order, and moves to the next address when one does not answer, sends a file whose signature does not hold, or sends one older than the newest it already accepted:

1. Your own source, if you set one in *Help and about* › **Your own update source**.
2. `www.tisty.app/update/`.
3. `rgment.dev/update/tisty/`.
4. `raw.githubusercontent.com/rgdevment/Tisty/manifest/`.
5. The addresses a signed manifest announced.

- **What each one sees**: this computer's network address and `tisty/<version>`. Nothing else.
- **Who that is**: the two domains go through Cloudflare and hand the request on to GitHub; raw and the downloads are GitHub's.
- **How often**: when Tisty opens and every six hours while it runs. **Check for updates** asks every address and keeps the newest.
- **Everything is signed**: the manifest and the channel files with SLH-DSA (and Ed25519 as a fallback), the installer with its own key. A file whose signature does not hold is never used, so a wrong address can only fail.
- **To stop it**: turn off **Check for updates automatically** in *Help and about*. Tisty then asks only when you press **Check for updates**.

[Each request in detail](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#the-request-tisty-makes-on-its-own).

## Your identity when you share

A pair of keys Tisty makes on this computer signs each document you share. The secret one never leaves your computers; the public one lets others check your signature. You can sign with an alias.

Your document is encrypted on this computer before it leaves, and the key that opens it travels in the link, after the `#`, which never reaches Folio. Your 24-word phrase is the backup of that identity: keep it outside Tisty, and nobody from Tisty or Folio will ever ask you for it.

[What Folio sees](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#sharing-by-link).

## Your agents in the Agents folder

The **Agents** folder keeps your agents' rules, skills and memory as documents. **Bring** only copies the files you tick; **Sync** also writes, on this computer, the files each agent reads, and each agent sends what it reads to the service it works with. It makes no network request, leaves out your agents' settings files (but one a skill carries in its own folder) and the credentials files it knows by name or shape, and never writes over a change made outside.

[What it reads, when, and what travels](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#your-assistants-files-in-agents) · [How to use it](AGENTS-Folder).

## The agents you connect

**Settings › Agents › Connected** reads your agents' settings files on this computer, to show how each one stands, and writes Tisty's own entry and hooks when you click. When the window opens with the door open, it also brings up to date the hooks an older Tisty wrote, and tells you which agents. Tisty's hooks read the step an agent takes, not the conversation: in Codex and Copilot CLI they look at each message you send only to find a skill's name. They keep, on this computer, marks and the lines that measure your hooks and skills, for up to 30 days, and the folder of a repository an agent pushed from.

[Which files, when and what for](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#the-agents-you-connect) · [The door you open for an agent](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#the-door-you-can-open-for-an-assistant).

## Plugins

Installing plugins is not offered yet. For the ones to come, and for Tisty's own:

- **No network.** A plugin runs in a frame of its own that loads only its own files, with WebRTC blocked. Today no plugin can send anything off your computer.
- **Only what you approved.** It reads the lists and folders you approved, and never your diary unless you approve the diary itself.
- **Sharing through a plugin.** Folio stays the default. A plugin may offer another way only with its sharing and network permissions approved, and only if you choose it. It then gets the document's text and title for its own servers, under its own terms. If it cannot share, nothing is sent.
- **Your agents read their guides.** When an agent asks, `tisty mcp` reads the guide of each plugin you allowed to offer one, from this computer, and serves it only while it matches what you approved.

[What each one reads and sends](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#plugins).

## No AI

Tisty does not use AI or machine learning on your data, and sends nothing to any model. The natural language is deterministic rules on your machine, and what [Brainsty](Brainsty-Network#alike) finds alike comes from a fixed Spanish–English word list that ships with Tisty and learns nothing from what you write.

If you connect an agent of your own through [[MCP|Agents-and-MCP]], whatever it reads goes wherever that agent goes. That door comes open on a new install. **Stop it**, in Settings › Agents › Door, closes it.
