# Changelog

## 0.71-beta (2026-12-26)

- The sound no longer cuts out for a moment between lines of dialogue (issue #2). This happened on Windows with an NVIDIA card: each new line stopped the whole game briefly, and with it music and background sounds.
- The sound plays on when the game is busy for a moment, as in the original. Only longer loading, such as a new scene or a saved game, is silent.
- The port takes the game in every language its program knows: besides English, French, German, Italian and Spanish also Hebrew, Hungarian, Japanese and US English, should such a copy exist. We know of none, so only a made-up Hungarian copy could be tried.
- `discworld-noir-rust.log` says which sound driver is used and when the game stood still, which helps when you report a problem with the sound.

Thanks to willow3100 for the report, the log and the two videos.

## 0.7-beta (2026-12-25)

- The French version works, with French texts, speech and pictures: put the images of its three discs in one folder.
- Installed copies whose `tin3_dxd.exe` was changed to run without the CD work too, such as the French one from issue #1. The port refused them as a different version. Your files stay as they are.
- The later release of the game without SafeDisc on its disc 1 needs no program added: its three discs are enough. The 1999 discs still need the program without SafeDisc from you.
- A game with files for only one language starts in that language, the pictures with writing on them included.
- Discs in another language than the installed game get a folder of their own, such as `discworld-noir-rust-game-fr`. Before, the port ignored them and started the installed game. The installed game and its saves stay as they are.
- You can pick any one of the three disc images in the launcher, with the other two in the same folder. `.cue` and `.ccd` files can stay beside them. If a disc is missing, the launcher says so.
- Lines that were now and then missing from `discworld-noir-rust.log` are written.

Thanks to willow3100 for asking for the French version and sharing the details of their copy, and to k1yr5 for helping in issue #1.

## 0.6-beta (2026-12-23)

- A new scaling, *Enhanced*, with clearer text and outlines (AMD's FidelityFX Super Resolution 1). It is the default now. If you played 0.5-beta, your saved choice stays, usually *Smooth*: change *Scaling* on the launcher's *Graphics* tab, or press F8 in the game.
- *Gamma Correction* is in the game's options now and makes the picture brighter.
- The arrow keys move the pointer, as the game's manual says.
- Alt+X asks whether to quit, Alt+F4 quits at once, and Alt+Enter switches between fullscreen and a window.
- *Restart Game* and then *New Game* works after loading a save from disc 2; the game ended there with "Cannot find the file alfredo.scn!".
- Options changed in the game are kept when you close the window.
- When a save can't be written, for example because the disk is full, a note in the game says so.
- The game's own error messages are in `discworld-noir-rust.log`, and on Linux a crash leaves a report there too, which helps when you open an issue.

## 0.5-beta (2026-12-21)

The first public release.

- Discworld Noir (Perfect Entertainment, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. No Wine, no compatibility settings, no SafeDisc driver, and the colours are right: the original draws 16-bit pixels, which today's desktops show in false colours.
- The whole game: a new game, walking, conversations, the notebook and the bag, cut scenes, the intro movie, speech, music and sound effects, saving and loading, and saves made with the original.
- Easy installation: from a folder with the three disc images (`.iso`, `.bin` with `.cue`, or Alcohol 120% `.mdf`, with or without subchannel data), from the original CD-ROMs (or mounted images) put in one after another, or from a game you have installed already. A zip or rar archive with the game's program works too.
- The program without SafeDisc comes from you: the launcher's *Add DRM-free program files* and *Add DRM-free program archive* rows keep it, and the discs' own SafeDisc program is named as such. Loma's fixed `dn.exe` works as well.
- English, Italian and Spanish texts; German runs with the German files added.
- A controller without set-up: the sticks move the pointer, buttons open the bag, the notebook and the other inventories, skip cut scenes, and type a save's name; the d-pad scrolls pages in the bag and the notebook. Left and right clicks, double click and the keyboard's own keys work too.
- Typing a save's name works with capitals, `-`, `_` and other characters that need Shift.
- The save list shows the newest save first.
- Scaling (F8): *Smooth* (the default), *Sharp* and *Pixel-perfect*, always in the shape of the game's picture. *Vivid colours* (F6) in three levels: *Off*, *Light* and *Strong*.
- A window or fullscreen (F11), VSync on or off (F7), a frame counter (F10); the port's hotkeys can be moved on the launcher's *Hotkeys* tab.
- A launcher in the look of the game, with tabs for the game files, graphics, hotkeys and advanced settings, usable with the mouse, the keyboard and a controller.
