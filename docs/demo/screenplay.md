# Demo screenplay: the tedious way and the fast way

Status: a plan. Nothing in it is recorded yet. Where a line says what a
screen *will* show, the recording decides; a shot that does not come out as
written is rewritten here, never faked in the edit.

## What this film is, and where it sits

This is the demo of ONE use case: importing a vendor's filament profiles.
`bamboozle` is an assistant for the Bambu ecosystem and more use cases will
follow, each with its own demo.

So in the README the film does not sit at the top as "the bamboozle demo".
The top of the README says what the tool is in general. Below it, a "Use
cases" section holds one entry per use case; this film opens the entry
"Import vendor filament profiles", together with that use case's own
tedious-versus-fast table and its "what you get" notes. The title card and
the file names say the use case too: "Use case: vendor filament profiles",
`assets/demo-filament-import.webp`, `bamboozle-demo-filament-import.mp4`.
The file names in the deliverables table below are read with that suffix.

## The one idea

Three Polymaker filaments, one printer. By hand it is a browser, a zip, a
file dialog and a restart. With `bamboozle` it is three ticks and Enter, and
what lands in Bambu Studio is a real custom filament carrying the vendor's
values.

The viewer should be able to say that sentence after 40 seconds with the
sound off (a README video has no sound).

## Where it is recorded (ruled 2026-12-30: a dedicated Linux machine)

The owner ruled that recording happens in a dedicated, clean virtual machine
on BigOne, preferably Linux, with fresh installs and a clean background.
That machine exists and replaces the Windows stage described below; where
the two differ, this section wins.

- VMware guest `recorder` at `F:\VMs\recorder\recorder.vmx` on BigOne:
  Ubuntu 24.04 from Ubuntu's official cloud image (checksum matched the
  published one), 8 cores, 16 GB, 80 GB disk. User `demo`, reached with
  `ssh -J bigone demo@<guest ip>` (`vm.sh ip` gives the address).
- It has no monitor. The stage is a virtual 1920×1080 screen (`Xvfb :1`)
  with the `openbox` window manager on a solid `#0d1117` background. Windows
  are placed and driven with `xdotool` and `wmctrl`, and the screen is
  recorded with `ffmpeg -f x11grab`. So every take is a script run: the
  screenplay becomes code, and a retake is the same script again.
- Installed fresh: Bambu Studio 02.09.02.65 (the official Ubuntu 24.04
  AppImage, `~/apps/BambuStudio.AppImage`), Firefox, `xterm`, the Inter and
  Cascadia Code fonts. Studio starts there and shows its Setup Wizard;
  nobody is signed in.
- Start Studio there as `dbus-launch ~/apps/BambuStudio.AppImage` with
  `DISPLAY=:1`, detached with all three streams redirected, or the SSH call
  never returns.
- Windows-only details below (Edge, Windows Terminal, PowerShell, Extract
  All) read as Firefox, `xterm`, the shell and the file manager's extract.
  The install line in the film is the macOS and Linux one.
- Still to do there: finish Studio's wizard with the H2C, take a VMware
  snapshot named `stage` as the state every take starts from, write the
  stage and take scripts, dry-run both sides.

### The earlier Windows plan (superseded)

BigOne, the Windows workstation, in its own `jbob` desktop session.

- No personal data can leak: that account's Bambu Studio has never been
  signed in and holds no custom filaments, projects or printers of anyone's.
- It is the platform most users have, and it is the first run of the 0.3.0
  checkbox screen on Windows, so the recording is also a check.
- A fresh account gives a plain desktop with nothing to hide.

Stage set before the first frame, all of it written into a setup script so a
retake starts from the same state:

| Thing | State |
|---|---|
| Display | 1920×1080, 100 % scaling |
| Wallpaper | solid dark grey `#0d1117`, no desktop icons, taskbar auto-hidden |
| Notifications | Do Not Disturb on |
| Browser | Edge, a fresh profile, one window, one tab, no bookmarks bar, no extensions, downloads go to an empty `Downloads` |
| Terminal | Windows Terminal, PowerShell, font Cascadia Mono 20 pt, 100×24, prompt shortened to `PS> `, dark theme |
| Bambu Studio | 02.09.02.65, first-run wizard already done with one printer chosen (Bambu Lab H2C, 0.4 nozzle), not signed in, opened on **a new empty project** |
| bamboozle | not installed (the install is part of the film) |
| Windows | every recorded window is placed at exactly 1280×720, centred |

The three filaments: **PolyLite PLA**, **PolyLite PETG**, **PolyTerra PLA**
(common, recognisable, adjacent enough in the list to keep cursor travel short).

## How it is recorded

- Each side is recorded as its own continuous take, real time, one window at
  a time, with `ffmpeg` screen capture of a fixed 1280×720 region at 30 fps.
  No stills pretending to be video.
- Mouse moves are slow and straight; every click waits a beat before and
  after. Keys are typed at a human pace.
- Three takes per side; the cleanest one is used whole. No cuts inside a
  step. Waiting (downloads, Studio starting) is shortened only by a visible
  speed-up with a `×4` badge.
- Both sides start from the same stage set; the stage script is run between
  them so the tedious side leaves nothing behind for the fast side.

## The frame

Master canvas 1920×1080, dark `#0d1117`, one typeface for captions (Inter
Semibold) and one for code (Cascadia Mono). Accent green `#3fb950` for the
fast side, neutral grey `#8b949e` for the tedious side. Caption contrast is
at least 7:1.

```
+--------------------------------------------------------------+
|  THE TEDIOUS WAY                 |  THE FAST WAY             |
|  step 4 of 9 · 0:31              |  step 2 of 3 · 0:06       |
|  +----------------------------+  |  +---------------------+  |
|  |                            |  |  |                     |  |
|  |   close-up of the window   |  |  |  close-up of the    |  |
|  |   (cropped to the action)  |  |  |  window             |  |
|  +----------------------------+  |  +---------------------+  |
|  Download the presets            |  Tick what you want       |
+--------------------------------------------------------------+
```

Each pane is 928×696 and shows a *close-up* (the region of the window where
the action is, cropped and scaled), because a whole Studio window at half
width is unreadable in a README. Each pane carries its own step counter and
running clock. When the fast side finishes, its pane holds on the result
with a green "done" mark while the tedious side keeps going: that wait is
the argument.

## The story, shot by shot

### Cold open (3 s, full frame)

Title card: `bamboozle` wordmark, and under it "Three vendor filaments into
Bambu Studio. Two ways."

### Act 1: install (8 s, full frame, fast side only)

| # | Screen | Action | Caption |
|---|---|---|---|
| 1.1 | Terminal, empty prompt | The install one-liner is typed and run | Install: one command |
| 1.2 | Terminal | Installer prints `installed bamboozle 0.3.0 into …` | (none) |

Shown once, full frame, because it happens once. It is not counted in the
race.

### Act 2: the race (side by side, both clocks start together)

Left pane, the tedious way. Nine steps:

| # | Screen | Action | Caption |
|---|---|---|---|
| L1 | Edge, empty tab | Address typed: `presets.polymaker.com` | Open the vendor's preset site |
| L2 | Site, slicer chooser | Choose BambuStudio | Pick your slicer |
| L3 | Site, printer filter | Choose H2C | Pick your printer |
| L4 | Preset table | Scroll, tick PolyLite PETG, PolyLite PLA, PolyTerra PLA | Find and tick each filament |
| L5 | Site's restart notice, then Edge's download bubble | "Download Selected", Continue; the zip appears in Downloads | Download |
| L6 | File Explorer, Downloads | Right-click the zip, Extract All | Unpack |
| L7 | Bambu Studio, new project | File → Import → Import Configs | Open Studio's import |
| L8 | File dialog | Select the three `.json` files, Open; Studio's result message | Choose the files |
| L9 | Bambu Studio | Quit and start again (the vendor's own notice asks for it); open the filament list | Restart Studio |

Right pane, the fast way. Three steps:

| # | Screen | Action | Caption |
|---|---|---|---|
| R1 | Terminal | `bamboozle` typed and run; the checkbox screen opens with the H2C's filaments | Run it |
| R2 | Checkbox screen | Arrow down, Space on each of the three; the three rows show `[x]` | Tick what you want |
| R3 | Terminal, then Bambu Studio | Enter; three `installed:` lines; Studio opened, new project, filament list shows the three | Enter. Open Studio. |

The right pane then holds on R3 with "done in 0:xx" until the left clock
stops.

### Act 3: what you got (10 s, full frame, split)

Both panes show Studio's own Filament settings window for PolyLite PLA,
close-up on the header and the first values.

| Left | Right |
|---|---|
| The imported preset, as Studio shows it | The filament `bamboozle` installed |
| Caption states what the window shows (expected: a preset that inherits Generic PLA) | Caption: "A custom filament of its own. Vendor: Polymaker. The vendor's values." with flow ratio, temperatures and density ringed |

The left caption is written after the take, from what Studio really shows.
If the manual result turns out as good as ours, this act says so and the
film's claim is speed only.

### Act 4: change your mind (6 s, full frame, fast side only)

| # | Screen | Action | Caption |
|---|---|---|---|
| 4.1 | Checkbox screen, the three rows ticked | Space on one, Enter; `removed:` line | Untick to remove |

### End card (3 s)

Wordmark, the install one-liner, "No account. No telemetry. Nothing patched."

Target length 55 to 65 seconds.

## Fairness rules

- The tedious side uses the vendor's best manual path (multi-select and one
  zip), not a strawman of one download per file.
- Both clocks run at the same speed. A speed-up applies to both panes at once.
- Install time is shown but kept out of the race, and the end card says so
  in small type: "Race excludes the one-time install."
- Nothing on screen is edited, retouched or typed over.

## Deliverables

GitHub renders an image from the repository inline but does not play a
repository `.mp4` inline, so the README carries an animation and links the
film.

| File | Use | Format | Budget |
|---|---|---|---|
| `assets/demo.webp` (fallback `assets/demo.gif`) | Plays inline at the top of the README | 960×540, 12 fps, looped, palette tuned for dark UI | under 4 MB |
| `assets/demo-poster.png` | Still frame for link previews and the release page | 1280×720 | under 200 kB |
| `bamboozle-demo.mp4` attached to the GitHub release | Full quality, linked under the animation as "Watch in full quality" | 1920×1080, H.264, 30 fps, no audio, fast-start | under 8 MB |

The current `assets/demo-fast.gif` is replaced, not kept beside the new one.

Checks before it is published: the animation is watched once at README
width on GitHub in light and dark themes; every caption is read against its
shot; file sizes are measured and quoted.

## Where the work stands (2026-12-30, after the first scripted dry run)

- `scripts/demo/lib.sh`, `stage.sh` and `take-fast.sh` exist. A dry run of
  the fast take on the recorder went through install, the checkbox screen,
  three ticks and three `installed:` lines in 63 seconds. `take-tedious.sh`
  is a stub.
- The filaments are PolyLite PLA (row 30), PolyMax PETG (row 41) and
  PolyTerra PLA (row 45); Polymaker has no PolyLite PETG for the H2C.
- To fix in the fast take: Studio opens on its Home page with online models
  (noise). Keep the terminal above it while it loads, then show it already on
  the Prepare tab; the Prepare tab is at about x=456, y=228 inside the
  1280×720 window (add 320, 180 for the screen). The dry run left the three
  filaments installed and a Studio running; `stage.sh` resets that.
- The owner, watching the dry run, asked for three changes to the tool
  itself BEFORE the film is recorded, each to be a ledger step placed before
  `demo-film-is-recorded` (draft request: `target/req/ux.json`; each needs
  its failing test file first, or the ledger refuses the step):
  1. progress reporting: "fetching the vendor's list", each filament as it
     is installed or removed, a closing summary;
  2. a laid-out checkbox screen: aligned columns, header row, indentation;
  3. a welcome banner and visual styling (colour for cursor row and ticks,
     a styled key line).
  Then a release (0.4.0) so the film installs the improved tool.

## What has to be true first

1. BigOne's Studio under the `jbob` account has the H2C set up and no
   account signed in (to be read, not assumed).
2. `bamboozle` 0.3.0's checkbox screen works in Windows Terminal (never run
   there yet). If it does not, that is fixed and released before filming.
3. `ffmpeg` is on BigOne (it is not known to be; installing it is a download).
4. Edge's fresh profile shows no first-run prompts in frame.

## Order of work

1. Read BigOne's state (items 1 to 4) and write the stage script.
2. Dry run of both sides without recording; time each step; fix this
   screenplay where reality differs.
3. Record three takes of each side.
4. Edit on the Mac: panes, captions, clocks, cards.
5. Encode the three deliverables, measure, review on GitHub in a draft
   branch, then replace the README clip.
