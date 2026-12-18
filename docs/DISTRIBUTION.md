# How Tisty is distributed

Tisty reaches you in one of a few ways, and they do not all carry the same
terms. This page exists so nobody has to guess which one applies.

| What you have | Under what terms |
|---|---|
| The **source code**, from this repository | [AGPL-3.0](../LICENSE) |
| A **build you compiled yourself** from that source | [AGPL-3.0](../LICENSE) |
| A **signed build** from the releases page, or from a package manager that takes it from there | [AGPL-3.0](../LICENSE) |
| A **signed build** kept by an app store | The terms below, plus the store's own |
| A build under a **commercial licence** | [COMMERCIAL.md](COMMERCIAL.md) |
| The **contract** in `contracts/`, or a package made from it | [AGPL-3.0](../LICENSE), with an [additional permission](../contracts/ADDITIONAL-PERMISSION.md) that lets Folio include it under its own licence |

## The signed build on the releases page is the AGPL one

Signing a build and having it notarised does not change the licence it carries.
The installers and disk images on the releases page — and the copies that
Homebrew and the Windows Package Manager take from there — are the AGPL-3.0
program, and everything that licence grants over them is granted. Mirror them,
hand them to a colleague, put them on a USB stick: none of that needs anyone's
permission. The command line once published beside them, loose and as the
Homebrew formula `tisty-cli`, was retired; a copy installed only from that
formula stays on 1.30.

The AGPL asks one thing in return, and it is the same thing it asks of any
binary: whoever receives a build has to be able to reach the source that made
it. The releases page carries both, side by side, so pointing at it is enough.
The licence texts and third-party notices of everything compiled into it travel
inside the program too, under **About Tisty**.

## Why the store build is not simply AGPL

A licence is a grant of rights **to other people**. The copyright holder does
not grant rights to himself, so publishing this code under the AGPL-3.0 and
also publishing a signed build under different terms is not a contradiction —
it is the same author choosing twice.

That matters because the terms of service of the major app stores are not
compatible with the AGPL-3.0. Being able to publish there at all depends on the
copyright staying in one pair of hands, which is what the
[CLA](../CLA.md) is for.

**Nothing is withheld.** The store build is the same program, from the same
source, at the same version, and it is free there too. What the store adds is
its signing and its own convenience. Updating itself is not on that list: every
copy outside a store does it, a build you compiled yourself included. If you
would rather not use a store, compile it yourself: the source is here, and it is
complete.

## The terms for a store build

Mario Hidalgo García (rgdevment), and whoever holds the copyright after him,
grants you a **non-exclusive, worldwide, non-transferable licence** to install
and use the store's build, on any number of devices you own or control, for as
long as you like, personally or at work. A build already in your hands keeps the
licence it came with, whoever the project belongs to afterwards.

You may not redistribute **the store's copy** itself, decompile it, or remove
its signature — those are the store's conditions, not ours, and they are the
price of being listed there. The build on the releases page is the same program
under the AGPL, and it is yours to pass on. **None of this limits the source**:
everything the AGPL grants over the code stays granted, including your right to
build, modify and redistribute it under those terms.

The build is provided **as is**, without warranty of any kind, to the extent the
law where you live allows. That is the same warranty the AGPL-3.0 gives, worded
here so it is not a surprise.

## What the installer does to your machine

Little, and all of it reversible.

- It installs **under your own user account**, never machine-wide, so it never
  asks for an administrator.
- It puts the program in `%LOCALAPPDATA%\Programs\Tisty` on Windows — beside
  your other per-user programs, and deliberately **not** in the folder your
  tasks live in.
- The `tisty` binary your assistants start travels inside the installer, but
  **the installer adds nothing to your PATH**. While an assistant has a voice,
  Tisty itself adds its folder there, and taking the voice away takes it off
  again. (An installer did it once and destroyed a PATH doing it: the tool
  that builds Windows installers reads at most 1024 characters and writes back
  what it managed to read.)
- It registers the `tisty://` address and joins *Open with* for Markdown and
  calendar files. The default program for those files stays your choice, and
  uninstalling takes all of it away.
- **Uninstalling removes the program and leaves your data alone.** It takes
  its own settings and cache with it, the PATH entry if there was one and, with
  the Windows installer, the reminders it had booked with the system; your
  tasks, documents and attachments stay. Wanting the program
  gone is not the same as wanting your history gone. If you do want it gone,
  the folder is yours to delete.
- On macOS, `brew uninstall --cask tisty` closes Tisty first and leaves your
  data alone the same way. `brew uninstall --cask --zap tisty` takes
  everything: your tasks, documents and attachments, settings, cache and the
  start at login. The keychain keeps a cloud access until you disconnect
  first, as [PRIVACY.md](../PRIVACY.md) explains.
- **Some things stay on purpose.** An assistant you connected keeps its entry
  for Tisty, because uninstalling never edits another program's settings and
  an update must not cut an assistant off. To take it out, use *Remove* under
  Settings › Agents › Connected before uninstalling; if you install Tisty again
  instead, that list shows the entry pointing at a Tisty that is no longer
  there and offers to repair it. On Windows the window's view preferences stay
  in `%LOCALAPPDATA%\dev.rgdevment.tisty` unless you tick the box to delete the
  application data. The Microsoft Store runs nothing of an app's own when it
  removes it, so there `%USERPROFILE%\.tisty` stays whole, cache included.
- **To take every trace off a computer**, each release carries a clean-up
  script beside the installers, checked like them by `SHA256SUMS` and the
  attestation. It uninstalls Tisty whichever way it came, through Homebrew,
  the installer, winget or the Store, and then removes what is left, the
  `tisty` command your assistants start included. It backs your store up to
  the desktop first and stops if it cannot, and it asks before it removes this
  computer's copy of your recovery phrase. It never touches an assistant's
  own settings, however its entry for Tisty got there. `--dry-run` on macOS
  and `-DryRun` on Windows list what it would remove and touch nothing.

  ```console
  $ bash ~/Downloads/tisty-clean-<version>-macos.sh
  > powershell -ExecutionPolicy Bypass -File .\tisty-clean-<version>-windows.ps1
  ```

## What it does with your data

Nothing. Tisty stores your tasks on your own machine and sends nothing of yours
to a server of ours. Synchronisation, when you turn it on, copies files into a
place **you choose** — your own Google Drive, OneDrive or WebDAV server, or a
folder something else keeps in step — and what happens there is between you and
whoever runs it. The one exception is a document you press **Share** on, which
goes sealed to Folio, a separate service. A task you press **Save to my
calendar** on goes out another way: your browser carries its title, day and
link to Google or Outlook, and Tisty makes no request of its own. See
[PRIVACY.md](../PRIVACY.md).

Stores report their own aggregate figures — downloads, crashes, versions — to
the developer account. That comes from the store, not from the program, and it
carries no personal data of yours.

## Where a build is authentic

Only two places:

- The **releases page** of this repository, where every artefact carries a
  SHA256 checksum and a [Sigstore](https://www.sigstore.dev/) attestation tying
  it to the commit, workflow and runner that produced it. Verify it with:

  ```sh
  gh attestation verify <file> --owner rgdevment \
    --signer-workflow rgdevment/Tisty/.github/workflows/release.yml
  ```

- The **stores and package managers** listed in the README.

A build from anywhere else is not ours, however it is named.

There is a third check, and it is the only one the program enforces on its own:
an update Tisty offers to install is verified against a public key compiled into
the copy already on the machine. A build signed with any other key is refused,
whatever it claims to be. A release is not published until every update in it
has been checked against that same key. The private half is held by the
maintainer alone and cannot be rotated — if it were lost, every installed copy
would go on working
and simply stop being able to update itself.

A copy kept by the Microsoft Store is the one exception, because it downloads
nothing itself: it asks the Store what it has and lets the Store install it. What
signs the package there is the Store, on publication, and the key above never
comes into it.

## What a build of your own leaves out

Syncing straight with Google Drive or OneDrive needs values fixed into the
program when it is compiled. They are not in this repository, because they
belong to this project's Google and Microsoft clients and its signing keys, not
to the code:

| Build input | What it is |
|---|---|
| `TISTY_GOOGLE_CLIENT_ID` | The Google OAuth client the sign-in page names |
| `TISTY_GOOGLE_CLIENT_SECRET` | That client's secret, which Google asks a desktop client to send along |
| `TISTY_MICROSOFT_CLIENT_ID` | The Microsoft public client the OneDrive sign-in names; it has no secret |
| `TISTY_CLOUD_POLICY_KEY` | The minisign public key that `cloud.json` — the signed file that can lower the daily limits or pause syncing on every copy — must be signed with |
| `TISTY_FEED_KEY` | The minisign public key the update feed (`release-manifest.json`, `latest.json`, `candidate.json`) must be signed with |
| `TISTY_FEED_PQ_KEY`, `TISTY_FEED_PQ_KEY_SPARE` | The minisign SLH-DSA public keys (`U0…`, 56 characters, different from each other) the feed's `.minisig2` signatures are checked against first; the build refuses any other shape |

A fork or a build compiled without the first two offers no Google Drive, and
one without the third offers no OneDrive: the choice does not appear and no
request to that provider is ever made. WebDAV needs nothing compiled in, since
the person brings the server and the password; it, folder sync and everything
else work the same. Without the policy key, the cloud works with the
limits the program ships with and never asks for `cloud.json`. Without the
feed key, the build reads the update feed without checking its signature. To
offer the cloud in a build of your own, register your own Google and Microsoft
clients and set your own keys; this project's are not to be reused.

Sharing with Folio needs nothing compiled in: its address and the key that checks
its limits are in the source, so a build of your own reads the same file.

## Questions

<rgdevment@tisty.app>. If your situation is not covered here, ask before
assuming — a short email is cheaper than a wrong guess in either direction.
