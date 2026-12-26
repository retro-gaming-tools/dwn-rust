# Discworld Noir, recompiled

A native Windows and Linux version of Discworld Noir, made by translating the game's original Windows program statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/retro-gaming-tools/dwn-rust/releases.

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need Discworld Noir for Windows (1999, 3 CDs), an installed copy, with its program tin3_dxd.exe without SafeDisc protection, or with Loma's fixed dn.exe beside it. The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

## Enhancements

- **Native on Windows and Linux** (AppImage): no Wine, no compatibility settings, no SafeDisc driver. The original draws 16-bit pixels, which today's desktops show in false colours; the port draws them right.
- **Controller support**: a full layout without set-up. The sticks move the pointer, and buttons open the bag, the notebook, the other inventories and the options, skip cut scenes and type a save's name ([controls](#controller)).
- **Easy installation**: the port installs the game from a folder with the three disc images, or from the original CD-ROMs (or mounted images) put in one after another, or uses a game you have installed already.
- **A launcher** in the look of the game (a brick wall, gas lamps and rain), which finds and checks your game files.
- **A window or fullscreen**, switched with F11 while you play, and **VSync** on or off (F7).
- **Scaling**: the game's 640 x 480 picture shown *enhanced* (the default: as large as fits the screen, with clearer text and outlines, by AMD's FSR 1), *smooth* (the same size, softer), *sharp* (crisp pixels at any size) or *pixel-perfect* (whole-number steps, with bars round it), chosen on the launcher's *Graphics* tab or with F8 while you play.
- **Vivid colours**: richer colours in three levels, *off*, *light* and *strong*. On the launcher's *Graphics* tab, or F6 while you play.
- **A frame counter** (F10).
- **Saves of the original** load, and the port's saves are the original's files.

## The launcher

![The launcher](release/launcher.png)

The launcher opens before the game. Your choices are saved in `discworld-noir-rust.settings.ini` beside the program (beside the `.AppImage` file on Linux), and `--play` on the command line skips the launcher.

The settings are on tabs along the top: **Main**, **Graphics**, **Hotkeys** and **Advanced**. Change tab with LB and RB on a controller, Q and E, or a click on the tab. Escape or B goes back to *Main*, and leaves the launcher from there. *Start game* and *Quit* stay at the bottom of every tab.

**Main**

- **Game files** (information only): where your copy of the game is, and which version was found, or what's missing.
- **Choose folder...**: pick a folder in a dialog. You can also drop a folder or a disc image onto the window.
- **Choose a disc image or game file**: pick any one of the game's three disc images, with the other two in the same folder (see *Starting*), or any file of an installed game.
- **Add DRM-free program files**: pick a folder with the game's program without SafeDisc (`tin3_dxd.exe`, and `cw3220.dll` if the game's folder lacks it). *DRM-free* here means a program that has no SafeDisc copy protection in it. It is checked, and kept in a `discworld-noir-rust-program` folder beside the program. Shows *Added* once kept.
- **Add DRM-free program archive**: the same from a zip or rar file. A zip is read by the port itself; a rar needs `bsdtar`, `unrar` or 7-Zip on your computer.

**Graphics**

![The graphics tab](release/launcher-graphics.png)

- **Display**: *Window* or *Fullscreen*.
- **VSync**: *Off* by default; *On* shows each picture at the screen's refresh, so none is torn. The same as F7 in the game.
- **Scaling**: how the picture fills the window, always in the shape of the game's picture (the 640 x 432 part it draws in), with bars where the window is another shape. *Enhanced* (the default) follows the edges in the picture and then sharpens it (AMD FidelityFX Super Resolution 1): text and the characters' outlines get clearer, and the painted backgrounds change little. It needs the graphics card's OpenGL, and looks like *Smooth* without it or in a window smaller than the picture. *Smooth* blends the pixels into each other, which is soft at large sizes. *Sharp* keeps the inside of each pixel flat and blends only its edge: crisp at any size. *Pixel-perfect* uses whole-number steps (two times, three times ...) with no blending and black bars round the picture, so the picture is smaller than the window unless it fits a whole number of times; in a window smaller than the picture it is *Sharp*. The same as F8 in the game, which goes through the four in turn.
- **Vivid colours**: *Off* by default. *Light* and *Strong* make the colours richer: each colour moves further from the grey of the same brightness (*Light*: 20% more colour; *Strong*: 40%), and the brightness of the picture stays as it was, so the game's dark scenes don't get darker. The game's night scenes are muted on purpose, so *Light* is the one to start with. The same as F6 in the game, which goes through the three in turn. It needs the graphics card's OpenGL.

**Hotkeys**

- Change the port's own keys (vivid colours, VSync, scaling, frame counter and fullscreen, listed by their default keys): choose a row, press the new key or controller button (B or Escape cancels); *Reset to defaults* brings back F6, F7, F8, F10 and F11.

**Advanced**

- **Skip launcher next time**: *On* starts the game straight away from then on. `--launcher` on the command line, or Shift held while the port starts, brings the launcher back.
- **Files kept** (Linux only): *Beside program*, or *Home (XDG)* for settings, logs, unpacked discs and installs in your home folders. A change counts at once; files already there aren't moved.

When something is wrong with the game files, the whole message is shown on a page of its own; *Start game* shows it again.

The launcher works with the mouse, the keyboard (arrow keys to choose and change, Enter to confirm, Escape to go back or quit) and a controller (d-pad to choose and change, A to confirm, Start to start the game, B to go back or quit, LB and RB to change tab).

In the game, **F11** switches between fullscreen and a window, **F10** shows or hides a frame counter, **F6** goes to the next level of vivid colours, **F7** turns VSync off and on, and **F8** goes to the next scaling (a short note on the picture says what was set, and the choice is kept for the next start). These belong to the port: the game never sees them. Move them on the launcher's *Hotkeys* tab if you need those keys. The game's own keys, from its manual: the arrow keys move the pointer, Space is a click, Return a double click and Ctrl a right click; F1 opens the options, F2 the bag, F3 the notebook and F4 the other inventories; in the notebook and the bag Page Up and Page Down scroll a page and Home and End go to the start and the end; Escape skips a cut scene or closes a window; Alt+X asks whether to quit, and Alt+F4 quits at once (both with the left Alt key). Alt+Enter does the same as F11. *Gamma Correction* in the options makes the picture brighter. A double click of the left mouse button works as Return does.

## Supported versions

The port needs *Discworld Noir* for Windows (Perfect Entertainment, 1999) with its program `tin3_dxd.exe` in a copy without SafeDisc protection. A later release has such a program on its disc 1, so its three discs are all you need. The 1999 discs don't: add the program yourself. The port runs the code of the program, so only these are taken:

| Version | Program | SHA-256 (first 8 digits) | Where it comes from |
|---|---|---|---|
| 1.0 (English, Italian, Spanish) | `tin3_dxd.exe` and `cw3220.dll` | `1cc182c6` and `c5b10d9b` | The retail discs or an installed game for the data, with the program added by the launcher's *Add DRM-free program files* or *Add DRM-free program archive* |
| 1.0, with a fixed program | `dn.exe` | `8632d8b2` | The same, with that program beside the game or added |
| 1.0, release without SafeDisc (French) | `tin3_dxd.exe` and `cw3220.dll` | `ae0bcdd0` and `c5b10d9b` | Its own three discs or an installed copy: nothing to add |
| 1.0, with a CD patch | `tin3_dxd.exe` and `cw3220.dll` | `f5a56e81`, `0c16d1aa` or `99af232a`, and `c5b10d9b` | An installed copy whose program was changed to run without the CD. The port uses the program without that change; your file stays as it is |

The program on the 1999 discs is a SafeDisc loader. The port doesn't take it and says so, naming the *Add DRM-free program files* row. One program serves every language, with the language files of your copy: English, French, German, Italian and Spanish are tested. The game's program also knows Hebrew, Hungarian, Japanese and US English, and the port takes a copy in one of these the same way, but we know of no such release. The game starts in the language your copy has; with several, choose one in the game's Options, *Sound/Subtitles* menu.

To see your file's value, open a terminal in the folder and run `sha256sum tin3_dxd.exe` (Linux), `Get-FileHash tin3_dxd.exe` (Windows PowerShell) or `certutil -hashfile tin3_dxd.exe SHA256` (Windows Command Prompt).

Other releases of the program are refused with the reason. A file with the same code as the supported one and some other bytes different starts with a warning in the launcher: please report how it goes.

## Starting

**Installing from disc images:**

1. Put the images of **all three discs into one folder**: `.iso`, `.bin`, `.img` or Alcohol 120% `.mdf` files. `.cue` and `.ccd` files can stay beside them. Keep only one image of each disc there, so not two languages in one folder.
2. In the launcher, use *Choose folder...* and pick **that folder**, or pick any one of the images in it. You can also drop either on the window. The launcher then shows *3 disc images*. If it shows a problem instead, *Start game* says what is missing.
3. With the 1999 discs, add the program without SafeDisc (see below).
4. Press *Start game*. The game is installed once (about 1.2 GB) and starts.

In the launcher, pick your installed game's folder, any file in it, or the folder with the three disc images, or drop it on the window. Then add the program without SafeDisc with *Add DRM-free program files* or *Add DRM-free program archive*, unless your game folder or your disc 1 already has it (the launcher then says *Found: 1.0*).

- **An installed game** runs where it is. A read-only folder (such as a mounted disc) is copied once into a `discworld-noir-rust-game` folder beside the program.
- **A folder with the three disc images** is installed at *Start game* into `discworld-noir-rust-game` beside the program, as the game's own installer would (about 1.2 GB); the images are only read. A later start uses the installed copy. Discs in another language than the installed copy get a folder of their own, such as `discworld-noir-rust-game-fr`, and the first copy keeps its saves.
- **The original CD-ROMs, or mounted images, one after another**: put in or mount disc 1 and pick its drive (on Windows its drive letter, such as `D:\`). The launcher says *Found: 1.0, disc 1 of 3*. *Start game* copies disc 1, asks *Put disc 2 in a drive*, looks for it in every CD drive, and then does the same for disc 3. Escape stops it and keeps nothing. This is new: please tell us how it went, whether it worked or not and what the launcher said, in an issue with `discworld-noir-rust.log`.
- **German**: the English install with the German files added (`german.idx`, `german.smp`, `german.txt`) shows the German texts and speech. A folder with images of the three German discs installs like the English one (images of the three discs as `.mdf` files were tried). The Compiware forum offers the German files as a patch: [Discworld Noir - German Patch](https://www.compiware-forum.de/downloads/file/962-discworld-noir-german-patch/).
- **French**: a folder with images of the three French discs installs like the English one, with French texts, speech and pictures. The release without SafeDisc needs no program added.
- **Saves** are in the game folder's `save` folder, as with the original, so saves of the original load too. If the disk is full, the game shows *Not saved: the disk is full*.

## What works

- A new game, walking, conversations, the notebook and the bag, cut scenes and the intro movie.
- Speech, music and sound effects.
- Saving and loading, and saves of the original.
- Skipping the intro, cut scenes and conversations with Escape.
- Installing from a folder with the three disc images, and using an installed game.
- Mouse, keyboard and controller.

### Controller

Any controller SDL knows works, without set-up. In play:

| Control | Does |
|---|---|
| Left stick | Move the pointer |
| Right stick | Move the pointer slowly, for small targets |
| A, RT | Left click |
| B, LT | Right click |
| X | Return (the keyboard's double click) |
| Y | Space (the keyboard's click) |
| D-pad up, down | Page Up and Page Down while the bag or the notebook is open (they scroll a page); the Up and Down arrow keys otherwise |
| D-pad left, right | Nothing |
| Start | Escape: skip a cut scene or conversation, close a window |
| Back | F1, the options and the save and load screens |
| LB | F2, the bag with the items |
| RB | F3, the notebook |
| Left stick click | F4, the other inventories (when the game has one) |
| Right stick click | Show or hide the frame counter |

When the save screen's name field is open, A types the next number as the name (one more than the highest number-named save), and the next A confirms it; the triggers still click, so the tick and Cancel stay reachable. A name typed on a keyboard works as before.

## Known limits

- With the 1999 discs, the game's program without SafeDisc has to come from you (see *Supported versions*): the port doesn't take, unpack or remove the protection.
- There is no anti-aliasing: the game draws its pictures on the processor at 640 x 480, so there are no 3D edges for the graphics card to smooth.
- The controller has no buttons for the Home and End keys of the notebook and the bag (to go to the start and the end); the keyboard has them. The d-pad's up and down do the Page Up and Page Down scrolling.

If something doesn't work, please open an issue and attach `discworld-noir-rust.log`, which is beside the program (beside the `.AppImage` file on Linux; under `~/.local/share` with *Files kept* on *Home (XDG)*). After starting again, it's `discworld-noir-rust-previous.log`.

## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `src/`: the game's code, translated to Rust by the recompiler. Don't edit it by hand: it's regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the Windows functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with `src/` and the rest of this repository. No difference means the published code is exactly what the recompiler makes from the game.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo retro-gaming-tools/dwn-rust

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `src/code/` is only summarised, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the Advanced tab; a label that starts `graphics:`, `sound:` or `advanced:` puts the row on that tab, whatever its kind), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") { return o_XXXXXXXX(cpu); }`. `//! launcher-choice: LABEL = A | *B | C` gives a row with several values (`*` marks the default), read with `host::mod_choice(cpu, "FILE")`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `src/code/` is translated from the program files of the original game, including the Microsoft C runtime it comes with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `discworld-noir` by the recompiler in `recompiler/`.
