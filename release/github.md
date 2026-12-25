Discworld Noir Recompiled: Discworld Noir (Perfect Entertainment, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Discworld Noir for Windows** (the 1999 release on 3 CDs, as discs, disc images or an installed game), and its program `tin3_dxd.exe` without SafeDisc protection, or Loma's fixed `dn.exe` beside it. A later release has that program on its disc 1; for the 1999 discs, the launcher adds it from a folder or an archive. No game data is included.

## Changes in 0.7-beta

- The French version works, with French texts, speech and pictures: put the images of its three discs in one folder.
- Installed copies whose `tin3_dxd.exe` was changed to run without the CD work too, such as the French one from issue #1. The port refused them as a different version. Your files stay as they are.
- The later release of the game without SafeDisc on its disc 1 needs no program added: its three discs are enough. The 1999 discs still need the program without SafeDisc from you.
- A game with files for only one language starts in that language, the pictures with writing on them included.
- Discs in another language than the installed game get a folder of their own, such as `discworld-noir-rust-game-fr`. Before, the port ignored them and started the installed game. The installed game and its saves stay as they are.
- You can pick any one of the three disc images in the launcher, with the other two in the same folder. `.cue` and `.ccd` files can stay beside them. If a disc is missing, the launcher says so.
- Lines that were now and then missing from `discworld-noir-rust.log` are written.

Thanks to @willow3100 for asking for the French version and sharing the details of their copy, and to @k1yr5 for helping in issue #1.

The install from the original CDs on a real drive is still not tried on every system: please tell us how it went.

The full history is in `CHANGELOG.md`.

## Downloads

- `discworld-noir-rust-0.7-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `discworld-noir-rust-0.7-beta-linux-x64.AppImage`: make it executable and start it.
- `discworld-noir-rust-0.7-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window, then add the program without SafeDisc if the launcher asks for it.

## Status

No anti-aliasing (the game draws on the processor, at 640 x 480). If something doesn't work, please open an issue and attach `discworld-noir-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/dwn-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The *Enhanced* scaling is based on AMD FidelityFX Super Resolution 1, Copyright (c) 2021-2024 Advanced Micro Devices, Inc., under the MIT licence (`FSR1-LICENSE.txt` in the downloads).
