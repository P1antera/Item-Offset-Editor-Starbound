# Starbound Item Pose Editor

An early Windows utility for previewing how Starbound items look in a character's hands and tuning their offsets outside the game, then save the result back to the item or export it as a patch.

![Starbound Item Pose Editor preview](assets/preview.png)

I built this small tool with Codex and Claude to avoid repeatedly launching the game just to test an item's offset. The project is still in an early stage, and I may add more features and rendering compatibility as my own needs evolve.

## Install

Download and run the [Windows x64 installer (2.1.1)](https://github.com/P1antera/Item-Offset-Editor-Starbound/releases/download/V2.1.1/Starbound.Item.Pose.Editor_2.1.1_x64-setup.exe). It installs for the current user and requires no local build. For updates, check the [Releases page](../../releases).

To update, run the newer installer over your existing installation. Your settings, including the selected Starbound directory, are kept.

## Usage

The editor checks common Steam libraries for Starbound. If it cannot find your game, choose the Starbound folder that contains `assets`. The app remembers your selection.

Use **Browse** or drag an `.activeitem` into the window to open it. The ActiveItem path field suggests up to eight recently opened items. You can open files from the unpacked game assets or a mod folder. The editor reads the item file and any sprites supplied by the mod directly. Character sprites and any base-game assets referenced by the item are loaded from `assets/packed/`.

If your Starbound installation only has `assets/packed.pak`, use the game's asset unpacker to create `assets/packed/` before previewing. Run this PowerShell command from the Starbound folder.

```powershell
.\win32\asset_unpacker.exe .\assets\packed.pak .\assets\packed
```

Choose a stance and adjust offsets or rotations in the preview. You can drag to aim and flip the character's facing direction. Both fixed-template and randomly generated guns are supported.

Press `Ctrl+Z` to undo and `Ctrl+Y` or `Ctrl+Shift+Z` to redo. Both actions are also available in the preview toolbar.

### Saving

- **Save to file** writes your changes back into the `.activeitem`. Only the values you changed are rewritten, so comments, key order and formatting stay as they were. Before writing, a dialog lists every changed value (old → new); nothing is written until you confirm. Tick "make a .bak backup" there (off by default) to copy the file as it is right before that save to `<name>.activeitem.bak`. An existing `.bak` is never overwritten, so it holds the version from the first save made with the box ticked; if you saved earlier without it, that version already includes those earlier changes.
- **Export patch…** writes a Starbound JSON patch (`<name>.activeitem.patch`) with just your changes. Use it for vanilla items or items from other mods: place it in your own mod at the same path as the original item (the editor shows that path after exporting).

## Development Build

Install Rust with the MSVC toolchain, Node.js 20+, and the **Desktop development with C++** workload from Visual Studio 2022 Build Tools. Then run the following in this directory:

```powershell
npm install
npm run build
```

To build the installer locally, run `npm run installer`; it is written to `src-tauri/target/release/bundle/nsis/`.
