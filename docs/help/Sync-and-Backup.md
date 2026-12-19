# Sync and backup

Tisty always works on this computer. Want your work on another one too? Tell it where to leave the copies. The rest it does on its own.

There is nothing in the middle: no account, no server, no one else's daemon.

If you sync nothing, syncing opens no connection at all. The few other requests Tisty makes are in [[Privacy]].

## Choosing the folder

Tisty offers you two ways:

- **Google Drive, OneDrive, iCloud and Dropbox**, and on Windows also **Proton Drive, Tresorit, Filen, pCloud, Sync.com, Syncthing and Resilio Sync**: whichever it finds installed, with the folder already worked out. Tresorit, Filen and pCloud are found by the drive letter their own program mounts, so that drive has to be connected. Syncthing and Resilio Sync are offered when they keep a single folder in step with another device; with several, choose yours with **any other folder**.
- **any other folder** both computers reach: a NAS, Syncthing, an external disk you plug in on Fridays.

> [!IMPORTANT]
> Whoever moves that folder up and down is **your provider's program**, not Tisty. If it is not running, your work waits in the folder until it is. Syncing gives you redundancy, not time travel: if you delete a task, the deletion travels too.

**To see whether it works**

**Settings › Sync** has **Sync now**. It tells you when it ran and whether something came back or was written to the folder.

**With no program in between**

Three services can be connected directly, with no program of theirs on the computer:

- Google Drive: see [Syncing through Google Drive directly](#syncing-through-google-drive-directly).
- OneDrive, since 1.31: see [Syncing through OneDrive directly](#syncing-through-onedrive-directly).
- A WebDAV server of your own, since 1.32: see [Syncing through your own WebDAV server](#syncing-through-your-own-webdav-server).

What Tisty keeps in any of those three can also be encrypted: see [Encrypting your cloud](#encrypting-your-cloud).

**If a machine leaves a folder**

It writes a short note in it, `README - Tisty.txt`. The note says where its copies went and how to come back. It takes the note away when it chooses that folder again.

## A place that already holds a Tisty

You open Tisty on another computer and pick a folder, or your Google Drive, that already holds a Tisty. What happens depends on what this computer has.

**If this computer is empty**

Empty means it holds nothing of yours yet: only the guide and the starting lists Tisty puts there the first time it opens.

1. **A new computer joins without asking.** Tisty takes what the folder or your Google Drive already holds. If you already typed your 24-word phrase here and the folder holds another person's Tisty, it takes nothing on its own: it asks (see below).
2. First it keeps what this computer had in a backup, inside Tisty's private folder.
3. You see **«Bringing your Tisty from …»**, naming the folder or Google Drive, with a moving bar and counts as things arrive.
4. The history comes first, with your tasks. Then documents. Attachments last.

The more the place holds, the longer this first round takes.

You don't have to wait: **Keep working while it arrives** lets you into Tisty while the round goes on. The foot of the sidebar keeps counting what arrives.

If you close Tisty, it carries on where it left off next time.

**If something fails**

- A single failed round does not hold you back: you go in and later rounds keep trying.
- Only when it keeps failing does Tisty stop to say what stands in the way, with **Go in anyway**.
- If you went in before it finished and the round could not finish, the foot of the sidebar says why.

**If this computer already has something of yours**

Something of yours is a task, a document, a list of your own or a change to the guide.

1. Tisty takes nothing on its own. It asks you, naming the place:
   - **Merge the two**
   - **Keep this machine**
   - **Take what the folder has** (with Google Drive, **Take what Google Drive has**)
2. Whatever you pick, a backup is written first.
3. If a sync is under way, your choice waits for it to finish.

**If the place belongs to another person**

A Tisty is only ever one person's.

- If you already typed your 24-word phrase here and the folder holds another person's Tisty, Tisty takes nothing on its own: it asks.
- If what the place holds answers to another person's phrase, **Merge the two** is not there.

**If your cloud is encrypted**

A new computer is let in first: see [Your other computers](#your-other-computers).

## Confirming your machines

**Each machine signs what it writes.**

- One you already knew is recognised on its own when it updates.
- A new one (just installed or reinstalled) waits until you confirm it is yours.

**To confirm a new one**

1. A notice in the sidebar names that computer. **Confirm…** shows its twenty-digit code.
2. On that machine, open **Settings › Security**, under **Your computers**. **Show large** makes the code easy to read from across the desk.
3. Do the codes match? **Yes, it is the same** lets it through and brings in what it wrote. If not, **It doesn't match** keeps it out.

You do it once on each of your other machines.

- Until then, nothing that machine writes comes in.
- From then on, whatever does not answer to its key is turned away, and Tisty says so.

**Rename** there chooses how your other machines show this one. Left empty, it goes back to the system's name.

## When two machines write the same document

Tisty merges **block by block**.

You edit the introduction on one machine. Someone edits the closing paragraph on the other. Both land with nothing to answer.

Only a real overlap becomes a question. The window shows the two side by side, and you keep **This one**, **The other** or **Both**.

**Earlier versions do not travel**

A document's [earlier versions](Documents#earlier-versions) stay on each machine:

- Each machine keeps what was replaced on it, what a change from another machine replaced included.
- Each one prunes them on its own.
- A new machine starts without them, even once it holds all your documents.

For example:

1. You write «Rina's walks» on Mario's laptop in the morning.
2. You correct it in the afternoon, with your desktop off.
3. The morning's text never reached the desktop. There the list shows it as **Not on this computer; Mario's laptop keeps it**.
4. It is read and gone back to on the laptop.

## An agent's work reaches your other computers

While Tisty is running, even closed to the tray, what an agent writes in Tisty syncs within a few seconds. It does not wait for the next round.

- When Tisty is not running, nothing travels.
- Before you leave a computer mid-task, ask your agent to leave the task ready and let Tisty sync before you close it. More in [Switching agents mid-task](Agents-and-MCP#switching-agents-mid-task).
- Code you did not commit and push stays on that computer.

## Large attachments

By default, every machine carries every attachment. So any of them opens anything with the network off.

For files above **25 MB**, **Settings › Storage › Where large attachments stay** offers two other ways:

- keep only what this machine attached, and fetch the rest when you open it;
- leave them in the shared folder and nowhere else.

A local copy is only let go of after the one in the shared folder is found to hash the same. If the folder is not reachable, Tisty says so plainly.

## Backups

**Back up by hand, shared folder or not**: a shared folder is not a backup.

**To make a backup**

1. Open **Settings › Copies**.
2. Press **Create backup…**. It writes one zip with your whole history.
3. Keep it wherever you like.

**To restore it**

1. In the **Handle with care** zone of that same page, press **Restore from a file…**.
2. Before restoring, it shows you what is lost.
3. It goes no further until you tick **I understand this can't be undone**.

**What does not go into a backup**

What [Relay between your computers](Agents-and-MCP) notes never goes into a backup, and restoring one does not bring it back. Before a restore, this computer empties its relay file and syncs, so the old one does not stay behind.

**Earlier versions do go**

The zip also carries the [earlier versions](Documents#earlier-versions) of your documents this machine keeps. It is the only way to take them to another machine.

Restoring it swaps this machine's for the ones it brings, and their limit in days counts again from that day.

## Syncing through Google Drive directly

Since 1.30, Tisty can sync through your own Google Drive without Google's desktop program.

Here Tisty is the one talking to Drive. So, unlike with a folder, it knows when something is wrong and says so on the Google Drive card in **Settings › Sync**.

Whatever the card says, what you write is safe on this machine and goes up once the cause is gone.

### Connecting it

1. Go to **Settings › Sync › Turn on… › Your cloud service › Google Drive › Connect.**
2. Your browser opens on Google's own page. Sign in and allow Tisty to keep its copies there.
3. Press **Start uploading**. The first time, everything you have goes up. If you close Tisty or lose the network, it carries on where it left off.
4. Do the same on your other computer, with the same Google account.

Tisty asks only for a hidden space of its own in your Drive. So it cannot see anything else there, and its copies do not show up among your files.

**If your Drive already holds your Tisty**

- On a computer that holds nothing of yours yet, the card says **«Your Google Drive already holds your Tisty»** and the button reads **Sync** instead. Nothing has to go up first: Tisty brings what is there to this computer.
- A computer that already holds work of its own asks first (see [A place that already holds a Tisty](#a-place-that-already-holds-a-tisty)).

**If the round takes a while**

A round of syncing that runs past a minute says for how long on the **Sync now** button: **Syncing for 3 min…**. So a long first round never looks frozen.

**Only from the window**

It can only be connected from the window. Agents never reach the network. And a copy of Tisty built without the project's Google credentials does not offer the cloud at all.

**The check before you connect**

Before you sign in, and before a move to Drive starts, Tisty checks that Google answers.

- If a proxy, a filter at work or an antivirus is in the way, or if it inspects secure connections, or if Google is having trouble, Tisty says so in red there, in plain words, with **Check again**.
- If Google was only slow to answer, it says so in grey, and that you can connect anyway.

It never stops you from connecting, never goes around a proxy, and never runs on a round of syncing.

If you want the detail: it is one request to `www.googleapis.com` with nothing of yours in it, given up after 10 seconds.

### What travels, and what stays

**What goes up**

- Your history, your documents and their settings.
- If you used [Relay between your computers](Agents-and-MCP) in an earlier version and sent a project, also one small file per computer, with the branch and the git figures its agents left. It stays there unread, since Relay is off in this version. Your cloud may keep earlier versions of that file.

**Attachments**

- They stay on the computer they were added on. On another one, each comes down the first time you open it there.
- **Free up space**, in Settings › Storage, lets go of the attachments you have not opened in a while. The next time you open one, it comes down again.
- They are capped at 650 MB, on a task or in a document, as with a folder. And nothing over 750 MB is taken in from the cloud.

### What the card says

- **«Google no longer lets Tisty in»**: the permission was removed, from your Google account or with **Remove Tisty's access on every computer**, expired or was lost when Tisty was reinstalled.
  - Press **Reconnect** and sign in again. Meanwhile, everything stays safe on this computer. Once done, Tisty syncs on its own.
  - If your cloud is encrypted as well, the card shows you the steps: [Syncing again on a computer](#syncing-again-on-a-computer).
  - Removing access on one machine removes it on all of them, so each one will ask.
- **«This copy belongs to another account»**: you signed in with a different Google account from the one this copy already syncs with. Tisty stops rather than mix two accounts.
  - Press **Change account** and sign in with the one you used before.
  - If you really mean to sync with a different account, move there instead (below).
- **«Your Google Drive is full»**: your Drive has no room left. Tisty sends your tasks first. The rest, including what your other computers send, waits until you free up space in Drive or get more. **See storage** opens Google's page for it.
- **«Your cloud reached today's limit»**: every computer has its own daily allowance, so no single copy can spend the quota Google grants the project.
  - It is 2,000,000 requests' worth and 50 GB downloaded.
  - It is per computer, not per person.
  - When it runs out, syncing carries on the next day by itself.
  - **Cloud use today**, under **Free up space** in Settings › Storage, shows how much is left.
- **«Google asked to wait a little»**: Google is slowing everyone down for a moment. Tisty waits as long as Google says and carries on by itself. There is nothing to do.
- **«The cloud is paused for now»**: the project can pause syncing on every copy for a while, should its shared quota with Google be at risk.
  - The notice is signed, so nobody else can send it.
  - It lifts by itself.
  - **Turn off** on the card does the same on this computer only, until you turn it on again.
- **«Google is having trouble»**: the trouble is on Google's side. Tisty tries again by itself; there is nothing to do.
- **«Your cloud couldn't be reached»**: Tisty could not talk to Google.
  - If this computer is offline, that is all it says, and everything goes up once the connection is back.
  - If something else keeps standing in the way, it says what in red underneath: see below.

### When something stands in the way of Google

One failed round is a blip, and Tisty says nothing about it.

**When it keeps failing**

Rounds keep failing to reach Google: a second one in a row, or two minutes after the first one failed. Then:

- The card says what stands in the way, in red.
- The same words show after **Sync now**, at the foot of the sidebar and in a move that is waiting.

What stands in the way may change from one round to the next. It is still one stretch of failing, and the card names the latest.

A connection that drops halfway through a transfer is not said to be blocked: it is only tried again.

In every case, what you write stays safe on this computer and Tisty keeps trying by itself.

**What it may say, and what to do**

- **«Something has been blocking the connection with Google Drive for a while: it may be a proxy, a filter at your company or an antivirus.»**: something between this computer and Google turns Tisty away.
  - On a work or school network, ask whoever runs it to let Tisty reach `accounts.google.com`, `oauth2.googleapis.com` and `www.googleapis.com`.
  - On your own computer, check whether your antivirus or firewall blocks Tisty, and allow it there.
- **«A filter on your network or an antivirus is inspecting secure connections and Tisty cannot trust it.»**: something opens secure connections to look inside them. Tisty only sends your copies over a connection it can verify as Google's.
  - On a work network, ask for Tisty to be let through, that is, left out of that inspection.
  - On your own computer, look in your antivirus for the option that scans secure (HTTPS) connections, and leave Tisty out of it.
- **«Google Drive is taking a while to answer from this network.»**: the network is slow or crowded. There is nothing to do. If it lasts, trying another network tells you whether it is this one.

Tisty never goes around a proxy or a filter, and you should not either: do not switch off your company's protection on your own, ask for Tisty to be let through.

The same causes are said in red, with **Check again**, when you connect Google Drive or move to it.

### Leaving Google Drive

**To leave Drive**

1. Press **Move to another place…**. It takes your copies to a folder or back to this machine alone.
2. Tisty first brings home everything that lived only in Drive.
3. Then it tells your other computers where you went, so each one follows when it syncs.

Nothing is deleted in Drive unless you ask. **Delete my copies in Google Drive for good** deletes them afterwards. Since Tisty's space in Drive has no bin, they cannot be brought back.

**To stop one computer only**

Use **Disconnect this computer**, without moving the others. The copies stay in Drive.

### Where are my copies in Drive?

In a hidden space of your Drive that belongs to Tisty. They do not show up among your files, and only Tisty opens them.

- To take them out, move to a folder from Tisty.
- Disconnecting keeps them. Coming back later to the same account picks them up again.
- It picks them up also after *Disconnect from Drive* in **Google Drive › Settings › Manage apps**, which only withdraws Tisty's access.
- Only **Delete hidden app data** there deletes them, as does **Delete my copies in Google Drive for good** in Tisty.

## Syncing through OneDrive directly

Since 1.31, Tisty can sync the same way through your own personal OneDrive, without Microsoft's desktop program.

It works like Google Drive above: the same first round, the same card in **Settings › Sync**, the same check of the way before you sign in, and the same move to leave it.

**Connecting it**

1. Go to **Settings › Sync › Turn on… › Your cloud service › OneDrive › Connect**.
2. Your browser opens on Microsoft's own page. Sign in and allow Tisty to keep its copies there.

Tisty never sees your password.

**Where the copies are**

- In *Apps › Tisty* in your OneDrive. Unlike Google's hidden space, it is a folder you can see.
- Leave it to Tisty: what you change there by hand is read as a change from another computer.
- Deleting it sends your copies to OneDrive's recycle bin, where they can be restored.

**Long uploads**

They carry on where they were cut. A write that fails halfway is tried again.

**Letting go**

It is in the **Handle with care** zone of **Settings › Sync**:

- **Disconnect this computer** forgets the access on that machine only.
- **Remove Tisty's access on every computer** forgets it here and opens your Microsoft account in the browser. There you remove Tisty for every machine at once.

Your copies stay in your OneDrive.

**If you want the detail**

Before you sign in, Tisty checks that Microsoft answers, with one request to `graph.microsoft.com` that carries nothing of yours. Like Drive, it can only be connected from the window.

## Syncing through your own WebDAV server

Since 1.32, Tisty can keep its copies on a server of your own (Nextcloud, ownCloud, Synology and others). It talks to it over WebDAV, with no program in between and no browser sign-in.

It works like Google Drive above: the same first round, the same card in **Settings › Sync** and the same move to leave it.

**Connecting it**

1. Go to **Settings › Sync › Turn on… › Your cloud service › WebDAV**.
2. Type the **Server address**, your **User** and a **Password**.
3. Press **Connect**.

Before anything is kept, Tisty checks the server:

- It signs in with what you typed.
- It makes sure the server will not let two computers write over each other. If it would, nothing is connected.

Only `https://` addresses are taken, since the password travels with every request. Plain `http://` is refused, except to this very computer.

As with Drive and OneDrive, if a proxy, a filter at work or an antivirus stands in the way, Tisty says so in plain words, there and on the card.

**The password**

- It stays on this computer, kept by the system: the keychain on macOS, a file sealed for your user on Windows.
- It never reaches the log, a backup or a parcel.
- An app password from your server is better than your main one, since you can remove it there whenever you like.
- If the server asks again, Tisty only asks you for the password.

**Where the copies are**

In a *Tisty* folder inside the folder your address points at. Tisty touches nothing beside it.

You can see it on your server. Leave it to Tisty: what you change there by hand is read as a change from another computer.

**Your server sets the limit and the pace**

- What it has free is your ceiling.
- Tisty looks for changes every two minutes.
- Attachments always stay on this computer as well, so **Free up space** is not offered.

**Letting go**

- In the **Handle with care** zone of **Settings › Sync**, **Disconnect this computer** forgets the password on that machine only. It keeps your copies, here and on the server.
- To withdraw access on every computer, remove the app password, or change the password, on your server.
- **Delete my copies in WebDAV for good** deletes them from the server, which sends them to its bin if it keeps one.

## Encrypting your cloud

![On your disk, and in your cloud encrypted if you want: 24 words only you keep encrypt what goes to your cloud, and off your computers nobody reads it, not your provider, not Tisty](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/en-09-data.png)

Since 1.36, what Tisty keeps in your Google Drive, your OneDrive or your WebDAV server can be encrypted.

- The key comes from a 24-word phrase only you know.
- Whoever sees those files, your provider included, can no longer read your tasks or documents.
- What is on your computers does not change.
- A folder kept in step by another program is never encrypted.

### Turning it on

In **Settings › Security**, press **Encrypt my cloud…**. Before it starts, Tisty checks three things:

1. **Your phrase is written down.** If you have none yet, **Create my phrase** makes it on this computer. **Save as PDF** gives you a sheet to keep outside Tisty. Three of its words, typed back, confirm you wrote it down.
2. **The cloud has room.** While it encrypts, your cloud takes twice as much, until the old copy goes.
3. **Every one of your computers runs a Tisty that knows an encrypted cloud**, 1.36 or later. Tisty names any computer that is behind: update it, or remove it from your computers if you no longer use it.

Then **Encrypt my cloud** shows the progress.

- You can keep working, or close Tisty and it carries on where it was.
- Until the last step, cancelling loses nothing: what was there stays as it was.

**When it is done**

It says **«Your cloud is encrypted»**. The old unencrypted copy stays in the cloud until you press **Delete the unencrypted copy**.

- It deletes only the files whose encrypted copy is already there.
- Since it can't be undone, it asks you to tick **I understand this can't be undone** first.

A file too big for the provider to take encrypted is left out and stays as it is.

### Your other computers

**One that already synced with you gets the key on its own**

If your cloud lets it in, it gets the key without you doing anything. If it lost its access, **Reconnect** comes first.

It waits a moment and takes the key from another of your computers that has Tisty open. Meanwhile, it writes nothing unencrypted.

**A new computer is let in from one that already reads the encrypted cloud:**

1. On the new computer, choose **Let in from another computer**. It shows twenty digits.
2. On the other, open **Settings › Security › Let a new computer in** and type them.
3. Back on the new computer, press **It took them**. While the key is on its way, you see it under way.
4. Once it arrives, the new computer brings your encrypted cloud. The bottom bar and Settings › Security say how far it came.

If you type nothing, nothing is handed over.

**Or with your phrase**

On the new computer, **Open my cloud with the phrase** takes your 24 words. Only the cloud's key stays there, never the phrase.

If you also want that computer to keep the phrase, there is **Keep my phrase on this computer**, in **Your identity**.

Type them only there, in your own Tisty: nobody from Tisty or Folio will ever ask you for them, and anyone who does is trying to trick you.

**After it is let in**

If the new computer then keeps your cloud's history:

- It does not ask you about your other computers.
- The one that took its digits does not ask for it again.
- Each of your other computers asks you to confirm its code once, as with any new computer, since the key alone does not say which computer is yours.

Choose it within a week of typing the digits. After that, the one that took them asks once more.

### Syncing again on a computer

After reinstalling Tisty, or if the cloud withdrew its access, a computer may be missing two things to open an encrypted cloud: the cloud's permission and its key.

These show them to you as two steps, under **To sync on this computer**:

- your cloud's card, in **Settings › Sync**;
- **Encrypt my data in the cloud**, in **Settings › Security**.

**The two steps**

1. **Reconnect Google Drive** (or the cloud you use), with **Reconnect**.
   - Your browser opens and the card says «Finish in your browser; Tisty waits here.», with **Cancel**.
   - Then it says «Reconnected; getting your cloud ready…».
   - With WebDAV it asks for the password right there.
   - Once done, it stays as ✓ **Google Drive is connected**.
2. **Open your cloud with your 24-word phrase**, with **Open my cloud with the phrase**.
   - While the first is missing, it says «Available once you reconnect.».
   - Once done, it stays as ✓ **This computer has your cloud's key**.

**The second, without typing the phrase**

- On a computer that was already yours it says «Or wait: your other computers hand this one the key on their own as soon as one of them is on.».
- On a new one, «Or let this computer in from another of your computers that already reads the encrypted cloud, in Settings › Security.».

**Once both are there**

Tisty syncs on its own: there is no need to press **Sync now**. If you press it before, it tells you «Tried to sync, but it is not possible yet. The notice above says why.», and nothing is lost.

**Two buttons, the same 24 words**

Both ask for the same 24 words, and they do different things:

| | **Open my cloud with the phrase** | **Keep my phrase on this computer** |
|---|---|---|
| **Where it is** | In the steps, in **Sync** and in **Security** | **Settings › Security › Your identity** |
| **What stays on this computer** | Your cloud's key, never the phrase | The phrase, and the key with it |
| **What you can do afterwards** | Sync | Sync, **See the phrase**, and encrypt or decrypt your cloud |

**Example.** Jaime reinstalls Tisty on a laptop.

1. The tasks are there, but the card says **Microsoft no longer lets Tisty in** and shows the two steps.
2. Jaime presses **Reconnect**, signs in, and step 1 gets its ✓.
3. The desktop computer is off, so there is no waiting for the key: Jaime presses **Open my cloud with the phrase** and types the 24 words from the sheet.
4. The card starts syncing on its own.
5. Since that laptop is the one used for everything, Jaime goes to **Security › Your identity** and presses **Keep my phrase on this computer**.
6. Jaime types it again and reads «This computer now keeps your phrase.».

### What it does not hide

- Your provider keeps earlier unencrypted versions for a while, in its history and its bin.
- The names and sizes of the files, when they change and how many computers you have stay visible.

### Keep the phrase safe

The phrase is kept only on the computer where you made it and on the ones where you press **Keep my phrase on this computer**. **See the phrase**, in Settings › Security, shows it again on those.

A computer that does not keep it says so: «This computer does not keep your phrase: you created it on another computer, or Tisty was reinstalled on this one. Your tasks and documents are still here.».

It never passes through anybody's hands, so nobody can give it back to you. Without it or one of your computers, nobody can open your cloud, not even Tisty.

### Going back

**Decrypt my cloud**, in the same place, copies everything back unencrypted and deletes the encrypted copy.

Your other computers notice and keep syncing without you doing anything on each one. Your phrase stays yours.

## Moving to another place

Changing where Tisty syncs is a move, not a switch: everything you already have has to travel.

**Settings › Sync › Move to another place…** takes your copies between this computer alone, a folder, Google Drive, OneDrive and your WebDAV server.

**Before it starts**

1. The window says what will happen: what comes down, what goes up, whether your Drive has room for it, and which of your other computers will follow.
2. Tick **I understand the move takes time and can't be left halfway**.
3. Press **Move my copies**.

**It goes in two steps**

1. First everything that lives only in the place you leave comes to this computer: **Bringing from your cloud** or **Bringing from the folder**. That is because after the move Tisty no longer reads it.
2. Then it all goes to the new place: **Uploading to Google Drive** or **Copying to the folder**, with its bar and what is left, **12 files left**.

When both are needed, the window shows **Step 1 of 2** and **Step 2 of 2**.

**If it stops**

- Pauses are said as they are: **Google asked for a pause; it goes on at 14:05**, **No internet connection**, or how many seconds until it tries again.
- **Carry on** picks it up where it stopped.
- Nothing changes place until everything is there.

**Meanwhile**

**Hide and keep working** leaves the progress at the bottom of the sidebar. Keep Tisty open until it ends.

**When it ends**

Your other computers are told where you went, and each one follows when it syncs.

Those that never confirmed this computer do not: open Tisty there and choose the new place yourself.

If you have Google's desktop program, choosing its folder instead is faster and spends none of your daily allowance.

## After an update

Every event carries a version, and a machine only reads what it understands.

**When one machine updates before the other**

- If it updates to a version that writes something new, the other stops syncing **in both directions** until it updates too.
- Nothing is lost and nothing lands half understood.
- Update the machine that is behind, and the two carry on.

**The Diary**

The [Diary](Documents#diary) follows the same rule:

- **Diary** does not start it while any computer of yours runs a Tisty older than 1.48.
- Once it exists, your cloud or your folder asks every computer that reaches it for that version. So an older one stops before it receives any of it.

**A computer on Tisty 1.30 to 1.33**

Since 1.34, a computer still on Tisty 1.30 to 1.33 that reaches your cloud or your folder stops. It asks you to update it instead of writing over what a newer one left.

- Until you do, that computer does not sync.
- But nothing is lost: what it holds stays where it was and catches up once it is updated.
- A copy from a store may take a little while to receive the new version.

**Six-level folders**

Since 1.51, folders nest six levels deep instead of four. A computer still on an older Tisty stops syncing until it is updated; nothing is lost meanwhile.

**Tasks in layers**

Since 1.56, tasks are written in [layers](Tasks): a task takes the new form the first time someone writes on it.

- Before that first change, Tisty keeps one copy of your tasks and documents as they were, in a `before-schema-20` folder beside them. It is made only once, stays on this computer and is not synced or put in a backup.
- If that copy cannot be made, nothing is written, and Tisty tells you to check there is room free.
- A computer still on 1.55 or older that meets a 1.56 one stops syncing and writes on its own until you update it. Nothing is lost meanwhile.
- From 1.56 on, a computer that meets a newer Tisty while syncing writes no tasks, documents or attachments, takes in no parcel and restores no backup until you update it. Reading stays free, and so do starting this computer over and joining it to [a place that already holds a Tisty](#a-place-that-already-holds-a-tisty): those are the ways out.
- Turning sync off does not lift that stop. Updating does, or a later sync that reads every other computer's folder and meets nobody newer.

## Something changed on one machine and is not on the other

**With a folder**

Tisty writes to it and reads from it, and **what uploads it is your provider's own program**: Google Drive, OneDrive, iCloud, Dropbox, Syncthing.

If that program is not running, Tisty keeps saving your work fine. But it has no way to tell that nobody is picking it up.

**With Google Drive, OneDrive or WebDAV connected directly**

Tisty says what is wrong on its own card: see [What the card says](#what-the-card-says).

**Go through this in order**

The first three cover almost every case.

1. **Is your cloud program running?** Look for its icon in the menu bar, top right (macOS), or in the system tray next to the clock, hidden icons included (Windows). If its start-at-login is off, a reboot is enough to stop it. Open it and give it a few minutes.
2. **Is it paused or signed out?** An open client is not always syncing. Check in its own panel that it is not paused, that the account is still signed in, and that you have not run out of space.
3. **Is that folder among the ones it syncs?** Many clients let you choose folders. If the one you gave Tisty fell outside that selection, everything works except the one thing that matters.
4. **Is the other machine on?** It has to open Tisty to pick changes up. While it is off, your work waits in the folder.
5. **Is the other machine waiting on you?** In **Settings › Security › Your computers** it shows as **Waiting**. Confirm it (see above), checking that its twenty-digit code is the same on both. What it wrote meanwhile stays in the folder and arrives whole.
6. **Check with your own eyes.** Settings › Sync shows two dates:
   - **my last round**: when Tisty read and wrote in the folder. It does *not* mean anything was uploaded.
   - **something last arrived from another computer**.

   If the second has been still for days and your machines are on, the problem is there. **Open the folder**, look for your recent files, and check with your provider, from its website say, whether they are up there too.

**If all of that is fine**

**Settings › Sync › More options › Send everything again** copies everything of this machine's to the folder again, without asking whether it is already there. That is what you want when a cloud client skipped a file.

### Why does Tisty not warn me on its own?

Because it cannot know.

With a folder, Tisty talks to no cloud. It has no account of yours, no credentials, and no idea which provider (if any) is behind the folder.

It does not ask your provider's program either. So it shows you the facts it does know, instead of a verdict it cannot back.

### Is anything lost meanwhile?

No.

- Your work is complete on the machine where you did it.
- The log only appends: nothing is overwritten or dropped.
- As soon as the folder moves again, both machines catch up on their own, even if both were working at once.

If both wrote the same part of a document, you choose which stays (see [above](#when-two-machines-write-the-same-document)).
