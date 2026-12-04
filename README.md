# Starbound Item Pose Editor

An early Windows utility for previewing Starbound ActiveItem holding poses and quickly tuning offsets outside the game. It reads game and mod resources without modifying `assets.pak`; all parameter changes are preview-only for now and are never written back to an `.activeitem` file.

![Starbound Item Pose Editor preview](assets/preview.png)

I built this small tool with Codex to avoid repeatedly launching the game just to test an item's offset. The project is still in an early stage, and I may add more features and rendering compatibility as my own needs evolve.

## Install

Download `Starbound Item Pose Editor_x.y.z_x64-setup.exe` from the [Releases](../../releases) page and run it. It installs for the current user only, so no administrator prompt is needed.

To update, download the newer installer and run it over the existing install. It upgrades in place and keeps your settings, including the Starbound root directory you chose. If the app can't find your game on its own (it checks Steam's default libraries), pick the Starbound root once and it is remembered.

## Usage

`StarboundItemPoseEditor.exe` is included in the project root. Place the full folder inside your Starbound installation to let the app discover resources automatically, or choose the Starbound root directory in the interface after moving it elsewhere. Double-click the EXE to run it—Rust, Node.js, and a local build are not required.

The current preview supports fixed-template and random-template guns, arm aiming, left/right facing, base race templates, and mod ActiveItem files containing comments or raw newlines inside strings.

## Development Build

Install Rust with the MSVC toolchain, Node.js 20+, and the **Desktop development with C++** workload from Visual Studio 2022 Build Tools. Then run the following in this directory:

```powershell
npm install
npm run build
```

To build the installer locally, run `npm run installer`; it is written to `src-tauri/target/release/bundle/nsis/`.

## Releasing

No manual version bump is needed: push a tag such as `v0.2.0` or `V2.0.0` (or create a GitHub Release with a new tag). The `Windows installer` workflow sets the app version from the tag, builds the NSIS installer and attaches it to that Release. Version numbers must go up for the installer to treat it as an upgrade. To add the installer to a Release that already exists, open Actions → Windows installer → Run workflow and enter its tag.
