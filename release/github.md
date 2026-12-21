Discworld Noir Recompiled: Discworld Noir (Perfect Entertainment, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Discworld Noir for Windows** (the 1999 release on 3 CDs, as discs, disc images or an installed game), and its program `tin3_dxd.exe` without SafeDisc protection, or Loma's fixed `dn.exe` beside it. The launcher adds the program from a folder or an archive. No game data is included.

## Changes in 0.5-beta

The first public release.

- The whole game as a native Windows and Linux program: a new game, conversations, the notebook and the bag, cut scenes, the intro movie, speech, music, saving and loading, and saves made with the original.
- Installing from a folder with the three disc images (`.iso`, `.bin` with `.cue`, or Alcohol 120% `.mdf`), from the original CD-ROMs (or mounted images) put in one after another, or from an installed game. The install from the original CDs on a real drive is new and not tried on every system: please tell us how it went.
- A controller without set-up, mouse and keyboard.
- Scaling (*Smooth*, *Sharp*, *Pixel-perfect*), *Vivid colours*, a window or fullscreen, VSync and a frame counter, from the launcher or by hotkeys.
- English, Italian and Spanish texts, and German with the German files added.

The full history is in `CHANGELOG.md`.

## Downloads

- `discworld-noir-rust-0.5-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `discworld-noir-rust-0.5-beta-linux-x64.AppImage`: make it executable and start it.
- `discworld-noir-rust-0.5-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window, then add the program without SafeDisc.

## Status

No anti-aliasing (the game draws on the processor, at 640 x 480). If something doesn't work, please open an issue and attach `discworld-noir-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/dwn-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
