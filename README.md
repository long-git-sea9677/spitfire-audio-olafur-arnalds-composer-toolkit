<h1 align="center">Spitfire Audio Olafur Arnalds Composer Toolkit - Felt Piano and Chamber Strings Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3178c6?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Spitfire Audio Olafur Arnalds Composer Toolkit - felt piano library, chamber strings, soft synth textures, film scoring</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Audio Olafur Arnalds Composer Toolkit on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Download and Install</h2>

<p align="center">
  <a href="https://long-git-sea9677.github.io/spitfire-audio-olafur-arnalds-composer-toolkit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-mic mixdown export to the Library Manager so stereo stems can be rendered straight to WAV without opening a DAW.
* Fixed a hung note bug in the felt piano patch that appeared when the sustain pedal was held through a preset switch.
* Improved streaming performance for the chamber strings legato patches, cutting first-note latency on cold sample loads.
* Removed the legacy 32-bit VST2 wrapper; the toolkit now loads only as 64-bit VST3 or AAX.
* Updated the bundled sample decryption component to the current Spitfire release, resolving activation failures on recently updated Windows 11 builds.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | Stems export, pedal bug fix, 64-bit only loaders |
| 2026.2 | 2026-01-09 | New soft synth layer, faster patch browser, installer fixes |
| 2026.1 | 2025-11-21 | Chamber strings re-record, loop crossfade tuning, UI scaling |
| 2025.4 | 2025-09-30 | Felt piano velocity curves, activation repair, path handling |
| 2025.3 | 2025-08-12 | Texture browser, purge unused samples, crash fix on close |

## Core features

* Felt piano recorded with pedal noise and sympathetic resonance layers across the full keyboard range.
* Chamber strings section with divisi, con sordino and legato articulations mapped to modulation and expression controls.
* Soft synth and granular texture patches designed for layering under piano and strings.
* Unified patch browser with tag filtering, favourites and per-project recall of loaded instruments.
* Per-microphone mixing with close, room and wide positions, each routable to separate outputs.
* Sample purge and disk streaming controls to limit memory use on large projects.
* VST3 and AAX plug-in formats for 64-bit Windows hosts, with offline activation through the Spitfire app.
* MIDI learn mapping for expression, dynamics and mic blend on any hardware controller.

## Migration from previous versions

Version 2026.3 drops the 32-bit VST2 wrapper and moves all plug-in registration into the current Spitfire activation service. Existing projects that referenced the old VST2 entry will report a missing plug-in on first open and need the VST3 instance re-selected. Preset folders also moved from the per-user Documents location to the shared ProgramData path, so custom patches saved outside the library browser must be copied across manually. The felt piano and chamber strings sample content is unchanged, so no re-download of the full library is required.
​
Before upgrading, open the Spitfire app and run a library repair on the toolkit, then back up the `Presets` and `Mic Mixes` folders from your user Documents directory to a separate drive. Install 2026.3 over the existing version, launch your host, and re-point any missing VST2 tracks to the VST3 plug-in. Finally, copy your backed-up presets into the new ProgramData preset folder and confirm each patch loads in the browser.

## FAQ

### Does the toolkit still work in 32-bit Windows hosts?

No. Release 2026.3 removed the 32-bit VST2 wrapper, so the toolkit now requires a 64-bit host application on Windows 10 or 11. Users on older 32-bit hosts should stay on 2026.2 until their DAW is updated.

### Can I keep my custom microphone blends after updating?

Yes, but they must be moved. Custom blends saved under the old Documents path are not read automatically; copy the `Mic Mixes` folder into the new ProgramData location after installing, then reload each preset once.

### Why does a project report a missing plug-in after the upgrade?

The plug-in identifier changed when the VST2 wrapper was removed. Open the project, delete the offline instrument slot, and insert the VST3 version of the same patch; settings recall from the patch itself rather than the old slot.

### How much disk space does a repair or reinstall need?

A full reinstall of the sample content needs roughly the same space as the original download plus a small temporary cache. A repair pass through the Spitfire app checks existing files and only re-fetches damaged ones, so it typically needs far less free space.

## Notes

Spitfire Audio, Olafur Arnalds Composer Toolkit and associated names are trademarks of their respective owners. This page describes the Windows desktop release and is not affiliated with or endorsed by the vendor. Library content, activation and licensing are handled through the official Spitfire Audio application.

<!-- m:603903a82d -->
