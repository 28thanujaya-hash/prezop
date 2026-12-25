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
| Insert > Object | Keeps any file inside the presentation, shown as an icon; right-click > Save Embedded File gives it back | At most 100 MB; the file is not opened or edited inside PrezoP |
| Draw > Ink to Text | Turns pen writing into typed text | Separate printed letters, digits and common signs of the Latin alphabet, not joined writing |
| Review > Show Changes | Lists what changed since opening or since the last save; a click goes to the slide | Tells what changed, not who changed it |
| Picture Format > Edit Picture | Turns, flips, brightens or darkens; saves a copy for another program and loads it back | |
| View > Arrange All, Cascade | Puts the windows side by side or over one another | Two windows at most: the editor and the view-only second one |
| Chart Format > Text Effects, Format Text Effects | Shadow and glow on a chart's text | Not for treemap, sunburst and the other newer chart kinds; no reflection |

The code of the first nine, all but Move Split, started from PreseW's. Commands: `edit.repeat`, `edit.clipboardItems`, `edit.pasteItem`, `tools.recordMacro`, `tools.macros`, `tools.runMacro`, `tools.dictate`, `insert.model3d`, `draw.lasso`, `draw.inkToMath`, `draw.inkToText`, `insert.object`, `object.file`, `review.showChanges`, `chart.textEffects`, and in the window `app.screenshot`, `app.insertModelDialog`, `app.insertObjectDialog`, `app.saveObjectFile`, `app.savePictureCopy`, `window.arrangeAll`, `window.cascade`, `view.moveSplit`.

## 2026-12-25: own wording, names and colours

Asked for by the owner, so nothing in the app reads or looks like it was taken from Microsoft. Every button stays where it was, except the ones that led to the original makers' community (below); command ids and saved file formats are unchanged.

- Messages: the Accessibility Checker's all-clear and the Alt Text question are written in our own words.
- Names: SmartArt is now Diagram, WordArt is now Text Art, Office Clipboard is now Clipboard Pane, and the "Office Compatible" fonts are now Compatible. The saved tab key `SmartArt Design` stays; it shows as Diagram Design.
- The note for AI agents no longer calls the app a clone.
- Makers' links: the Discord links on the File Home page, the About page and the About window, and the link to the makers' website in About, are gone. The credits, licences and source link in About stay. The `?embedded` web option only hid the Discord link, so it is gone too.
- Check for Updates no longer asks the original makers' service, which would have offered their app. It says that new versions are installed by hand.
- Icons: the five Help buttons that shared the question mark have their own, drawn by us. Quick Layout, Change Colors, Refresh Data, Format Selection, Text Styles, Format Text Effects, Subtitle Settings, Reset to Cameo and Convert no longer repeat their neighbour's icon.
- "Get PowerPoint Mobile App" is now "Get Mobile App".

## Build

`.github/workflows/pre3-windows.yml` builds the `.msi` and portable `.zip` on GitHub's Windows machine on every push to `pre3` (or by hand from the Actions tab) and puts them on the "PrezoP latest build" release. Upstream DeckCraft workflows and Dependabot are removed on this branch because they need the makers' own secrets.
