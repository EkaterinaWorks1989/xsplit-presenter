<h1 align="center">Xsplit Presenter - Scene and Source Controller for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Xsplit Presenter - scene controller, multi-camera layouts, remote guest feeds, live production</i></p>

<p align="center"><img src="./assets/cover.png" alt="Xsplit Presenter on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Setup Button</h2>

<p align="center">
  <a href="https://ekaterinaworks1989.github.io/xsplit-presenter/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-source audio ducking toggle in the Mixer panel so guest feeds lower background music without touching the master fader.
* Fixed a crash when saving a show file that referenced a removed webcam device on reconnect.
* Improved scene switching latency by roughly 40 percent on layouts with more than eight sources.
* Removed the legacy DirectShow capture path; all camera sources now run through the Media Foundation pipeline.
* Updated the bundled NDI runtime to 6.2, which resolves discovery timeouts on segmented VLANs.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Audio ducking per source, faster scene switching, NDI 6.2 |
| 2026.1 | 2026-01-09 | Guest link reconnect, layout presets, webcam hot-plug fix |
| 2025.4.2 | 2025-11-21 | Multiview zoom, crop handles, crash fix on close |
| 2025.4.1 | 2025-10-30 | Stream deck profile import, color correction sliders |
| 2025.4 | 2025-10-14 | New layout editor, 4K preview, remote guest grid |

## Core features
​
* Coordinates scenes, sources, and transitions from a single controller window.
* Builds multi-camera layouts with draggable crop, scale, and position handles.
* Routes remote guest feeds into dedicated layout slots with per-guest audio control.
* Previews the full program output in a resizable multiview grid.
* Saves and reloads complete show files including sources, layouts, and mixer state.
* Captures cameras, capture cards, and desktop windows through one unified source list.
* Exports scene collections for reuse across machines on the same Windows account.

## Migration from previous versions

Show files from 2025.x load in 2026.2, but camera sources that pointed at the old DirectShow path are re-resolved through Media Foundation on first open, so a device that no longer reports a compatible format will appear offline until you reselect it. Layout presets and mixer settings carry over unchanged, and the settings folder has moved from `%APPDATA%\SplitmediaLabs\Presenter` to `%LOCALAPPDATA%\SplitmediaLabs\Presenter\2026`.

Before upgrading, open each active show file and use File > Export Scene Collection to write a backup to a local folder outside the old settings directory. After installing 2026.2, start Xsplit Presenter once, close it, then copy any custom stream deck profiles from the old `Profiles` subfolder into the new location and reopen your show files to confirm each camera source is online.

## FAQ

### Can I run a guest feed and a capture card in the same layout?

Yes. Each source occupies its own slot, and the layout editor lets you place a remote guest and a hardware capture card side by side with independent crop and scale values.
​
### What happens to my show file if a webcam is unplugged mid-broadcast?

The source switches to an offline placeholder and keeps its position in the layout, so reconnecting the device restores the feed without rebuilding the scene.

### Does the multiview window affect what goes to the program output?

No. The multiview is a preview surface only, and toggling its zoom level or grid density does not change the composition sent to your output.

### Can I share a scene collection with another operator?

Export it from File > Export Scene Collection, then import the resulting file on the other machine. Source bindings that reference local devices will need reselecting after import.

## Notes

Xsplit Presenter is developed by SplitmediaLabs. Xsplit and the Xsplit Presenter name are trademarks of SplitmediaLabs. Windows is a trademark of Microsoft Corporation. Feature availability and file behavior can differ between releases.

<!-- m:cb24dcb098 -->

