<img alt="zip - snlx.net's notes app" src="card.svg" style="text-align: center; margin: auto;">

Status: project done, need to write description

Deadline: 2026-12-27

## Usage

![ui sections](ui.png)

To manually open a note, type its name into the filename field. Press enter to attempt reading it or switch to the note body input and start typing to overwrite it.

The start date field dictates when the note is shown to you. When you press the `<-` or `->` buttons, the app cycles through the notes from oldest start date to newest up to today, ignoring the ones with their start date in the future. The 3 buttons at the bottom are for pushing the note to some later date (+1, +6 and +30 days).

The top bar is for copying the notes to external repos. You enter the repo name (which gets saved), the commit message (which doesn't), press the rocket, it copies the file, stripping the repo name from the file name if it's in there, stages it, commits, and pushes. If the destination folder is not actually a repo, the git commands will fail, but the file will still be copied, so this can be used for syncthing and whatnot.

## Installation & Autostart

MacOS: download the app, unzip it, go to System Settings ->  Login items & Extensions -> Add. Then ideally privacy & security -> full disk access and allow.

Windows: download the app, start it and allow execution. Press `Win+R`, type `shell:startup` and hit enter. Move the downloaded app into the folder that opened.

NixOS: add the project flake to your inputs and use the default exported package.

Other Linux (incl. Termux): clone the repo, install rust and `cargo build --release`.

## Accessing from a phone

[Set up Tailscale](https://tailscale.com/docs/how-to/quickstart) on both devices. Open `<computer-name>:4444` (mine is `saturn`, so `saturn:4444`) in the phone's browser. Create a homescreen shortcut to make it "an app".

## Storage

The notes live in `/Users/<you>/zip` on MacOS, `/home/<you>/zip` on Linux and `%userprofile%\zip` on Windows.

The repos directory is in `/Users/<you>/zip`, `/home/<you>/repos`, or `%userprofile%\repos`. If you want it somewhere else, symlink it.

## Why?

Why not Obsidian
- it's is taking a while to launch on my phone
- it feels bad (to me) when used to edit Typst files

Why not Markor / Logseq / Folea
- missing note repetition (I use the spaced repetition plugin in obsi)

Why now
- I've wanted to do this since [the why-obsi note](https://snlx.net/why-obsi),
  but didn't have enough time to prioritize the project
- I've figured out how I use Obsidian and it hasn't changed in half a year,
  so missing the plugin system shouldn't be an issue


<!-- zip 2026-12-24 zip !-->