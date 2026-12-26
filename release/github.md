Discworld Noir Recompiled: Discworld Noir (Perfect Entertainment, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Discworld Noir for Windows** (the 1999 release on 3 CDs, as discs, disc images or an installed game), and its program `tin3_dxd.exe` without SafeDisc protection, or Loma's fixed `dn.exe` beside it. A later release has that program on its disc 1; for the 1999 discs, the launcher adds it from a folder or an archive. No game data is included.

## Changes in 0.71-beta

- The sound no longer cuts out for a moment between lines of dialogue (issue #2). This happened on Windows with an NVIDIA card: each new line stopped the whole game briefly, and with it music and background sounds.
- The sound plays on when the game is busy for a moment, as in the original. Only longer loading, such as a new scene or a saved game, is silent.
- The port takes the game in every language its program knows: besides English, French, German, Italian and Spanish also Hebrew, Hungarian, Japanese and US English, should such a copy exist. We know of none, so only a made-up Hungarian copy could be tried.
- `discworld-noir-rust.log` says which sound driver is used and when the game stood still, which helps when you report a problem with the sound.

Thanks to @willow3100 for the report, the log and the two videos.

The install from the original CDs on a real drive is still not tried on every system: please tell us how it went.

The full history is in `CHANGELOG.md`.

## Downloads

- `discworld-noir-rust-0.71-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `discworld-noir-rust-0.71-beta-linux-x64.AppImage`: make it executable and start it.
- `discworld-noir-rust-0.71-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window, then add the program without SafeDisc if the launcher asks for it.

## Status

No anti-aliasing (the game draws on the processor, at 640 x 480). If something doesn't work, please open an issue and attach `discworld-noir-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/dwn-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The *Enhanced* scaling is based on AMD FidelityFX Super Resolution 1, Copyright (c) 2021-2024 Advanced Micro Devices, Inc., under the MIT licence (`FSR1-LICENSE.txt` in the downloads).
