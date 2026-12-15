<h1 align="center">Lost Marble Moho Debut 14 - 2D Vector Animation Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1f6feb?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Lost Marble Moho Debut 14 - 2D vector animation, bone rigging, smart bone actions, frame-by-frame drawing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Lost Marble Moho Debut 14 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://dataredowl295.github.io/lost-marble-moho-debut-14/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a Smart Bone Action editor panel that lets you record bone rotations directly onto timeline actions without leaving the rigging workspace.
* Fixed a crash when importing SVG files that contain nested clipping masks and gradient fills on the same group.
* Improved playback performance for scenes with more than 200 bone layers by caching bone transforms per frame instead of recomputing them.
* Added support for exporting frame-by-frame animation sequences as PNG with transparency and alpha premultiplication options.
* Removed the legacy 32-bit renderer from the Preferences dialog, so only the 64-bit render path is available going forward.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 14.3.2 | 2025-11-18 | Smart Bone Action editor, SVG mask fix, bone cache |
| 14.3.1 | 2025-09-30 | PNG sequence alpha export, timeline snapping fixes |
| 14.3.0 | 2025-08-12 | Bone hierarchy reorder, vector shape smoothing, undo stack |
| 14.2.4 | 2025-06-05 | Stroke interpolation fix, pressure tablet input, macOS notes |
| 14.2.3 | 2025-04-22 | Freehand tool lag fix, layer color tags, crash recovery |

## Core features

* Bone rigging with hierarchical bone layers, inverse kinematics, and per-bone constraints.
* Smart bone actions that bind bone rotation ranges to poses and switchable animation states.
* Frame-by-frame drawing tools with onion skinning, pressure-sensitive strokes, and fill bucket.
* Vector shape editing with point-level handles, curve smoothing, and stroke width profiles.
* Timeline with keyframe channels, easing curves, and per-layer visibility controls.
* Layer compositing with masks, blend modes, opacity, and group transforms.
* Import of SVG, PNG, and PSD layer files, plus export to PNG sequences and video formats.
* Project files saved in the native .moho format with autosave and crash recovery.

## Migration from previous versions

Version 14 opens projects saved by Moho Debut 12 and 13, but projects created in 14 use an updated bone action format and cannot be opened by older releases. The 32-bit renderer has been removed, and the Preferences dialog no longer exposes its legacy options. Keyboard shortcuts that referenced the old renderer menu entry have been reassigned to the 64-bit render path.

Before upgrading, back up your project folder and copy your `Documents\Lost Marble Moho` settings directory to a safe location. After installing 14, run the Tools menu import for keymap profiles if you customized shortcuts, then reopen each project once to let it re-save in the current format.
​
## FAQ

### Can I open Moho Debut 13 projects in version 14?

Yes, version 14 reads Moho Debut 12 and 13 project files directly. The first save in 14 converts the bone action data to the current format, so keep a backup of the original file until you confirm the rig behaves as expected.
​
### Why is the legacy 32-bit renderer missing from the Preferences dialog?

The 32-bit render path was removed in 14.3.2 because it no longer receives updates and caused output differences on Windows 11. All renders now use the 64-bit path, which produces the same output settings without the extra preference toggle.

### Where are my custom keymaps and tool settings stored?

Custom keymaps and tool settings live in `Documents\Lost Marble Moho` on Windows. Copy that folder before upgrading and restore it after install, or use the keymap import option in the Tools menu to load a saved profile.

### Does frame-by-frame drawing export with transparency?

Yes, PNG sequence export includes alpha options. In the Export dialog, choose PNG as the format, enable the alpha channel, and pick premultiplied or straight alpha depending on the compositor you use downstream.

## Notes

Moho and Lost Marble are trademarks of Lost Marble LLC. This page describes Lost Marble Moho Debut 14 for Windows and is provided for informational purposes; product names and version numbers belong to their respective owner.

<!-- m:069bbdb30d -->

