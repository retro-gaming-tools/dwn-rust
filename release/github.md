Discworld Noir Recompiled: Discworld Noir (Perfect Entertainment, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Discworld Noir for Windows** (the 1999 release on 3 CDs, as discs, disc images or an installed game), and its program `tin3_dxd.exe` without SafeDisc protection, or Loma's fixed `dn.exe` beside it. The launcher adds the program from a folder or an archive. No game data is included.

## Changes in 0.6-beta

- A new scaling, *Enhanced*, with clearer text and outlines (AMD's FidelityFX Super Resolution 1). It is the default now. If you played 0.5-beta, your saved choice stays, usually *Smooth*: change *Scaling* on the launcher's *Graphics* tab, or press F8 in the game.
- *Gamma Correction* is in the game's options now and makes the picture brighter.
- The arrow keys move the pointer, as the game's manual says.
- Alt+X asks whether to quit, Alt+F4 quits at once, and Alt+Enter switches between fullscreen and a window.
- *Restart Game* and then *New Game* works after loading a save from disc 2; the game ended there with "Cannot find the file alfredo.scn!".
- Options changed in the game are kept when you close the window.
- When a save can't be written, for example because the disk is full, a note in the game says so.
- The game's own error messages are in `discworld-noir-rust.log`, and on Linux a crash leaves a report there too, which helps when you open an issue.

The install from the original CDs on a real drive is still not tried on every system: please tell us how it went.

The full history is in `CHANGELOG.md`.

## Downloads

- `discworld-noir-rust-0.6-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `discworld-noir-rust-0.6-beta-linux-x64.AppImage`: make it executable and start it.
- `discworld-noir-rust-0.6-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window, then add the program without SafeDisc.

## Status

No anti-aliasing (the game draws on the processor, at 640 x 480). If something doesn't work, please open an issue and attach `discworld-noir-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/dwn-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The *Enhanced* scaling is based on AMD FidelityFX Super Resolution 1, Copyright (c) 2021-2024 Advanced Micro Devices, Inc., under the MIT licence (`FSR1-LICENSE.txt` in the downloads).
