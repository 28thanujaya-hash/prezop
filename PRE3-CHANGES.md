# PrezoP (Pre3) changes on top of DeckCraft

Branch `pre3` = storytold/deckcraft `main` (92476e1c, 17 Dec 2026) plus the items below.

## Fixes from open DeckCraft pull requests

| PR | What it does | Result |
|---|---|---|
| #1494 | Chart styling so PowerPoint draws our charts the same | **Skipped.** DeckCraft has since moved its PowerPoint file writer into the shared craft-libs library (#2276), so this change no longer has anywhere to go. It would have to be redone inside craft-libs. |
| #1019 | Chart value axis ends near the data maximum (axis min/max) | **Added** cleanly. |
| #1884 | Chart axis titles | **Added** cleanly. |
| #1878 | Gap between bars in bar and column charts | **Added.** Small clash with #1019 in the chart options command (both add options); kept both. |
| #2890 | Presenter View: second monitor, notes layout, next slide picture, timer | **Added.** Only the progress log clashed. |
| #2143 | Slide Show: pick the presentation monitor from the ribbon | **Skipped.** Written for the old screen code; DeckCraft has since rebuilt the ribbon and #2890 changed the same monitor code. #2890 already puts the audience and presenter on separate monitors and has "Swap displays". A ribbon monitor picker would need to be rewritten. |

Checks: `cargo test -p deckcraft-engine` passed (733 tests) and `cargo check -p deckcraft` built after the merges.

## Rebrand to PrezoP

Only what the user sees; internal crate and module names stay DeckCraft so upstream fixes still merge.

- Name PrezoP in the window title, title bar, Backstage, About, "About PrezoP", file dialog, PDF creator, saved-file application name, MCP title, Windows exe resources.
- Pre3 logo for the app icon, About and Backstage mark.
- About keeps the licence credit: "Based on DeckCraft by the ArtCraft Team and the DeckCraft contributors · MIT OR Apache-2.0".
- Settings, recovery and dictionary folders: `%APPDATA%\Pre3\PrezoP` (macOS `Application Support/Pre3/PrezoP`, Linux `~/.config/pre3/prezop`), so it never shares settings with a real DeckCraft.
- No update checks (they would offer the original DeckCraft).
- Installer: name PrezoP, publisher Pre3, folder `Pre3\PrezoP`, programs `prezop.exe` and `prezop-cli.exe`, new UpgradeCode and component GUID, own registry keys (`Software\Pre3\PrezoP`, `Pre3.PrezoP.Presentation`), so it installs beside a real DeckCraft without clashing.

## Grey buttons that now work

| Button | What it does | Limits |
|---|---|---|
| View > Move Split | Makes the slide list or the notes larger or smaller, or resets them | |
| View > Macros | Records, runs and deletes macros; kept with the settings | Records commands, not mouse dragging; steps too large to keep are left out and said so |
| Home > Office Clipboard | Lists the last 24 copies; a click pastes one | Only what was copied inside PrezoP |
| Home > Dictate | Types what Windows speech recognition hears | Windows only |
| Insert > Screenshot | Puts a picture of the screen behind PrezoP on the slide | Windows only; the whole screen, to be cropped |
| Insert > 3D Models | Draws a .glb, .obj or .stl file from one of six views | A still picture that cannot be turned afterwards |
| Draw > Lasso Select | Selects what a drawn loop encloses, single pen strokes too | |
| Draw > Ink to Math | Reads a handwritten equation into a text box | One line of text, not an equation object |
| Draw > Repeat | Does the last command again (F4) | |

The code for all but Move Split started from PreseW's. Commands: `edit.repeat`, `edit.clipboardItems`, `edit.pasteItem`, `tools.recordMacro`, `tools.macros`, `tools.runMacro`, `tools.dictate`, `insert.model3d`, `draw.lasso`, `draw.inkToMath`, and in the window `app.screenshot`, `app.insertModelDialog`, `view.moveSplit`.

## Build

`.github/workflows/pre3-windows.yml` builds the `.msi` and portable `.zip` on GitHub's Windows machine on every push to `pre3` (or by hand from the Actions tab) and puts them on the "PrezoP latest build" release. Upstream DeckCraft workflows and Dependabot are removed on this branch because they need the makers' own secrets.
