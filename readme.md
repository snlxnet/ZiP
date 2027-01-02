<img alt="zip - snlx.net's notes app" src="card.svg" style="width: 100%">

This project is [ai:0](https://0rwx.com).

Status: updating

## Usage

![ui sections](ui.png)

To manually open a note, type its name
into the filename field
(if the file exists, you can skip the extension).
Press enter to open.

The start date field dictates when the note
is shown to you. When you press
the `←` or `→` buttons, the app cycles
through the notes from oldest start date to newest
up to today, ignoring the ones with their start date
in the future. The 3 buttons at the bottom
are for pushing the note
to some later date (+1 and +6).
Pressing `e` on any of the buttons
will focus the editor,
pressing `esc` on the editor will focus the `←` button.

The top bar is for copying the notes
to external repos. You enter the repo name
(which gets saved), the commit message (which doesn't),
press the rocket,
it copies the file,
stripping the repo name from the file name
if it's in there,
stages it, commits, and pushes.
If the destination folder is not actually a repo,
the git commands will fail,
but the file will still be copied,
so this can be used for syncthing and whatnot.

To get a Typst preview, initialize a
[dyno](https://github.com/snlxnet/dyno) project
in the `zip` directory.
I'll be updating dyno over time
to make that workflow nicer.

## Installation & Autostart

Windows:
[download the app](https://github.com/snlxnet/zip/releases/download/v0.1.0/zip.exe),
start it and allow execution.
Press `Win+R`, type `shell:startup` and hit enter.
Move the downloaded app into the folder that opened.

MacOS: [download the app](https://github.com/snlxnet/zip/releases/download/v0.1.0/macos-app.zip),
unzip it,
go to System Settings → Login items & Extensions → Add.

NixOS: add the project flake to your inputs
and use the default exported package.

Other Linux (incl. Termux): clone the repo,
install rust and `cargo build --release`.

## Accessing from a phone

[Set up Tailscale](https://tailscale.com/docs/how-to/quickstart) on both devices.
Open `<computer-name>:4444`
(mine is `saturn`, so `saturn:4444`)
in the phone's browser.
Create a homescreen shortcut to make it "an app".

## Storage

The notes live in
`/Users/<you>/zip` on MacOS,
`/home/<you>/zip` on Linux and
`%userprofile%\zip` on Windows.

The repos directory is in 
`/Users/<you>/zip`,
`/home/<you>/repos`, or
`%userprofile%\repos`.
If you want it somewhere else, symlink it.

## Why / My workflow

[fleeting notes](https://www.namtao.com/obsidian-the-good-parts/) have been replacing more and more parts of [my previous system](https://snlx.net/why-obsi) until projects became fleeting notes continuously delayed by a day. If a note is not fleeting I will simply never see it again.

The mobile app for Obsidian takes a while to start up and load everything. The spaced repetition plugin is great on the desktop, but not on mobile as the delay buttons are missing. Writing Typst feels completely miserable, notepad would literally be better. I get it, the app wasn't designed for that...

So my current workflow is basically [PARA](https://fortelabs.com/blog/para/), but all notes are `#fleeting` (get shown to me every n days) and `#archive` is removed from the system (moved to other repos or fully deleted). For instance, this readme is no longer in the system.

## The update

- [x] a delete button please for this app
- [x] autoappend file extension when searching
- [-] add the date relative to today
- [x] keyboard controls
- [x] get rid of the move by month button
- [x] syntax highlighting

Typst things look like this: #figure(image("stuff"))
and this: #if thing {
  thing
} else [
  thing
]

wait what the heck
<!-- zip 2026-12-24 zip !-->