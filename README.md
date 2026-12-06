# Starbound Item Pose Editor

English · [简体中文](README.zh-CN.md)

Preview how a Starbound ActiveItem sits in a character’s hands on Windows. Adjust its offsets outside the game, then save your changes to the item or export a patch.

![Starbound Item Pose Editor preview](assets/preview.png)

I built this small tool with Codex and Claude to avoid repeatedly launching the game just to test an item's offset. The project is still in an early stage, and I may add more features and rendering compatibility as my own needs evolve.

## Install

Download and run the [Windows x64 installer (2.1.1)](https://github.com/P1antera/Item-Offset-Editor-Starbound/releases/download/V2.1.1/Starbound.Item.Pose.Editor_2.1.1_x64-setup.exe). It installs for the current user and requires no local build. For updates, check the [Releases page](https://github.com/P1antera/Item-Offset-Editor-Starbound/releases/latest).

To update, run the newer installer over your existing installation. Your settings, including the selected Starbound directory, are kept.

## Usage

The editor checks common Steam libraries for Starbound. If it cannot find your game, choose the Starbound folder that contains `assets`. The app remembers your selection.

Use **Browse** or drag an `.activeitem` into the window to open it. The ActiveItem path field suggests up to eight recently opened items. You can open files from the unpacked game assets or a mod folder. The editor reads the item file and any sprites supplied by the mod directly. Character sprites and any base-game assets referenced by the item are loaded from `assets/packed/`.

If your Starbound installation only has `assets/packed.pak`, use the game's asset unpacker to create `assets/packed/` before previewing. Run this PowerShell command from the Starbound folder.

```powershell
.\win32\asset_unpacker.exe .\assets\packed.pak .\assets\packed
```

Choose a character and a stance. The editor selects `idle` when available. For fixed-template and randomly generated guns, you can drag to aim, flip the character’s facing direction and adjust offsets or rotations. An offset of **0.125 units equals one game pixel** along that axis.

The front and back arm frame fields accept frame names such as `swim.3` and `run.5`. Leave a field blank to use the default pose. A grey example in an empty field is a typing hint. The preview shows a static pose and does not run the item’s Lua scripts.

Press `Ctrl+Z` to undo and `Ctrl+Y` or `Ctrl+Shift+Z` to redo. Both actions are also available in the preview toolbar.

### Saving

- **Save to file** writes your changes back into the `.activeitem`. Only the values you changed are rewritten, so comments, key order and formatting stay as they were. Before writing, a dialog lists every changed value (old → new); nothing is written until you confirm. Tick "make a .bak backup" there (off by default) to copy the file as it is right before that save to `<name>.activeitem.bak`. An existing `.bak` is never overwritten, so it holds the version from the first save made with the box ticked; if you saved earlier without it, that version already includes those earlier changes.
- **Export patch…** writes a Starbound JSON patch (`<name>.activeitem.patch`) with just your changes. Use it for vanilla items or items from other mods: place it in your own mod at the same path as the original item (the editor shows that path after exporting).

## Development Build

Install Rust with the MSVC toolchain, Node.js 20+, and the **Desktop development with C++** workload from Visual Studio 2022 Build Tools. Run the following from the repository root to build the Windows application and installer.

```powershell
npm install
npm run installer
```

The installer is written to `src-tauri/target/release/bundle/nsis/`.
