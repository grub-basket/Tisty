# Installation

Tisty runs on **Windows** and **macOS**.
There is no Linux build today and no mobile app.

## System requirements

- **macOS** 13.3 (Ventura) or newer, on a Mac with Apple Silicon or Intel.
- **Windows** 10, version 1809 or newer, or Windows 11, on a 64-bit Intel or AMD processor (x64).
- **WebView2** 111 or newer. It is the part of Windows that draws Tisty's window. It comes with Windows and keeps itself up to date. If your computer lacks it, the `.exe` installer adds it.

Do you use an agent that runs on Linux inside Windows, under WSL? It uses the Tisty installed on Windows. [[Agents and MCP|Agents-and-MCP]] tells how it connects.

## Windows

Pick one of these ways. You can also use the [direct download](#direct-download).

**Microsoft Store**
1. Open [Tisty in the Microsoft Store](https://apps.microsoft.com/detail/9PGVWXD8X93N) and install it.
2. The Store keeps it updated.
3. If you want an update on the spot, ask for it from **Settings › Help and about**.

**winget**
winget is the Windows Package Manager. It takes the signed installer from GitHub Releases and then stands aside, because Tisty keeps itself up to date.
1. Open a terminal.
2. Type this:

```console
> winget install rgdevment.Tisty
```

`winget upgrade rgdevment.Tisty` works too. `winget uninstall rgdevment.Tisty` takes it away like any other uninstall.

## macOS

**Homebrew**
Homebrew loads a tap that is not its own only once you trust it. So the first time, you add the tap and trust it.
1. Open Terminal.
2. Type these three lines:

```console
$ brew tap rgdevment/tap
$ brew trust rgdevment/tap
$ brew install --cask tisty
```

After that, Tisty keeps itself up to date.
The `tisty-cli` formula, which installed only the command line, is no longer published since 1.31. See [[Command line|Command-Line]].

## Direct download

[GitHub Releases](https://github.com/rgdevment/Tisty/releases/latest) carries the signed installers:

- Windows: `.exe`
- macOS: `.dmg`, one per chip: `aarch64` for Apple Silicon, `x86_64` for Intel.

Not sure which chip you have? Go to the Apple menu › *About This Mac*. Homebrew picks on its own.

## Are the downloads signed?

Yes.
- The macOS disk images are signed and notarised by Apple.
- The Windows installer is signed too.
- Tisty also refuses to install an update that is not signed with a key compiled into the copy you are running.

Which licence applies to which build is explained in [DISTRIBUTION.md](https://github.com/rgdevment/Tisty/blob/main/docs/DISTRIBUTION.md).

## The first time it opens

Tisty asks up to four things:

1. **Which language?**: English, Spanish or French. The window, the guide and the natural language all follow it; in French, the guide comes in English. You can change it whenever you like in **Settings › Look and window**.
2. **Where do you want your copies?**: your Google Drive, OneDrive or WebDAV server, a folder for [[syncing|Sync-and-Backup]], or nowhere if you only use one machine.
3. **What should Tisty call you?**: an optional alias to sign what you share. **Not now** skips it. It is not asked when the Tisty you join already has one.
4. **Do you use AI agents?**: **Yes, turn them on** turns on listening, skills and hooks for the agents it finds on this computer. **No, thanks** leaves them as they are. You can change it whenever you want in **Settings › Agents**.

Then it **writes you a guide and opens it**.
There is one exception: if the place you chose already holds your Tisty, it brings that instead.
The guide is an ordinary document in your own store, in a folder of its own. It is yours: read it, edit it or throw it away.
It shows from the inside what a document can hold.
To come back to it, go to **Settings › Help and about** and click **Open the guide**.

Everything else has an obvious default, which you can change later.
Tisty starts with the computer and waits out of the way.

## Settings

Click the gear at the foot of the sidebar. Settings opens on **Overview**, which tells you how everything stands, and **Search a setting** finds any setting by its name.
Its ten pages, in four groups, are described one by one in [[Settings]].

## Updates

**When it checks**
- Tisty checks whether a newer version exists once when it opens, and once a day after that. It sends nothing to ask.
- A Microsoft Store copy asks the Store when it opens and every six hours.

**If there is a new version**
A line appears in **Settings › Help and about**, and **Overview** puts it under **To attend to**.
- A Microsoft Store copy is updated by the Store. The line has an **Update** button once the Store offers it to this computer.
- A copy that owns its own folder gets a button.

**When it downloads**
Tisty downloads nothing until you press that button.
Or until you turn on **Install updates automatically**, in **Help and about**. Then the next versions download quietly and install when you quit or open Tisty, never while you work.
- It is off until you turn it on.
- Tisty offers it right after it updates.
- It is not there on the Store's copy.

**If something fails**
- If an update fails, **Download from the website** opens the download section of tisty.app.
- If checking for or installing a version fails, the error shows on that same row.

**Release candidates**
Turn them on with **Take release candidates**, in **Help and about**.
On the Microsoft Store copy that row says **Doesn't apply here**. The Store keeps that copy up to date and offers no release candidates.

Details in [[Privacy]].

**On Windows, when Tisty closes to update**
If the Store or an installer closes Tisty to replace it, Windows opens it again by itself.
- A window that was in view comes back in view.
- A window hidden in the tray comes back hidden.
- What you had just typed on a document or a task's page is kept. The same goes when Windows shuts down.

A crash, a hang or a restart does not reopen it. Neither does a copy that ran for less than a minute.

## Where your data lives

- **Windows:** `.tisty` in your user folder. It is hidden, and closed to the other accounts on the computer. To see it, turn on **Hidden items** in File Explorer's **View** menu.
- **macOS:** `Library/Application Support/tisty` and `Library/Caches/tisty` in your home folder.

To find it fast:
1. Open **Settings › Storage**. It shows the path.
2. Click **Show folder** to open it.

## Your antivirus

On Windows, the antivirus checks every file Tisty has just written before Tisty can open it again.
That adds a few milliseconds to each write. On a test computer, about 6.5 ms where it would take about 1.
You will hardly notice it. Tisty works well as it is.

If you write a lot, or several agents write at once, you can leave Tisty's data folder out of the scan:
- In **Windows Security › Virus & threat protection › Manage settings › Add or remove exclusions**, add the folder `.tisty` in your user folder, or the one **Settings › Storage** shows if you moved it.
- Or in PowerShell, as administrator: `Add-MpPreference -ExclusionPath "$env:USERPROFILE\.tisty"`. If you moved the folder, put its path instead.

It is optional, and it has a cost: the antivirus no longer looks at that folder, nor at the files you attach or receive in Tisty, which live there too.
With another antivirus, look for its exclusions instead.

## Uninstalling

Uninstalling takes the program away and **leaves your tasks and documents where they are**.
So if you reinstall, you find them as they were.
To leave for good, delete that folder yourself.

**If you use Agents, the hooks or Tisty's skills**
What Tisty wrote in your agents' folders stays there.
If you do not want it, take it out before uninstalling, from **Settings › Agents**:
- The skills, with **Turn off on this computer**.
- The hooks, with their switch under each agent.
- The Agents files, by deleting their documents with **Take away too**. The ones you left, with **Review** on the Agents card.

A copy you changed stays until you take it away.
[Hooks and skills](Hooks-and-Skills) and [the Agents folder](AGENTS-Folder#deleting-a-rule-or-skill) tell it.
