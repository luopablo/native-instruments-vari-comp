<h1 align="center">Native Instruments Vari Comp - Vintage Tube Bus Compressor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Native Instruments Vari Comp - tube compressor plugin, bus dynamics, vintage compressor VST, Windows audio plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Native Instruments Vari Comp on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📥 Launch the Installer</h2>
​
<p align="center">
  <a href="https://luopablo.github.io/native-instruments-vari-comp/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a sidechain high-pass filter control to the detector path with selectable 60 Hz, 120 Hz, and 200 Hz settings.
* Fixed a gain reduction meter freeze that occurred when switching between stereo and mono instances during playback.
* Improved preset loading speed in the Browser pane by caching waveform thumbnails per preset folder.
* Updated the bundled VST3 wrapper to the current SDK build for better host compatibility in recent DAW releases.
* Removed the legacy 32-bit VST2 target from the installer package.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2.4.0 | 2025-11-18 | Sidechain high-pass filter, meter freeze fix, faster preset loading |
| 2.3.2 | 2025-08-04 | VST3 wrapper update, macOS host compatibility fixes, installer cleanup |
| 2.3.1 | 2025-05-27 | Fixed parameter recall on project reload, corrected GR scale labels |
| 2.3.0 | 2025-03-11 | New attack curve presets, revised output trim range, UI scaling fix |
| 2.2.4 | 2024-12-09 | Stability fixes on Windows 11 24H2, reduced idle CPU usage |

## Core features

* Emulates a vintage tube compressor topology with a feedback detector stage.
* Provides threshold, attack, release, ratio, and makeup gain controls.
* Delivers sample-accurate gain reduction metering in both dB and VU views.
* Ships as a VST3 plugin for 64-bit Windows hosts.
* Includes a factory preset bank organized by bus, drum, and vocal use cases.
* Supports A/B comparison with linked parameter states for both slots.
* Offers automatic gain compensation that tracks the makeup control.
* Scales the interface cleanly from 100% to 200% for high-DPI displays.

## Migration from previous versions

Version 2.4.0 drops the 32-bit VST2 build and moves user presets to the shared Native Instruments user content folder. Existing projects that referenced the old VST2 plugin ID will not resolve until the plugin is reinserted as VST3, and any custom preset saved under the old path must be copied forward manually.
​
Before updating, open the old plugin and export any custom presets you want to keep, then back up the contents of your previous preset folder to a separate drive. Install the 2.4.0 package, launch your host, rescan the VST3 folder, and import the exported presets through the Browser pane's Import command.
​
## FAQ

### Which plugin formats does Vari Comp install on Windows?

The current installer places a 64-bit VST3 in the standard Common Files VST3 directory. The 32-bit VST2 build was retired in 2.4.0, so hosts that only scan VST2 will no longer see the plugin.

### Can I use Vari Comp on the master bus without clipping the output?

Yes, provided you lower the makeup gain to match the reduction. The output trim runs from -12 dB to +12 dB, and the automatic gain compensation follows the makeup control so the bus stays level.

### Where are my custom presets stored after the update?

They live under the Native Instruments user content folder in Documents, in the Presets subfolder for Vari Comp. Presets saved by versions 2.3.x and earlier remain in the old location until you copy them over.

### Does the sidechain filter affect how the compressor reacts to low end?

It does. Enabling the 120 Hz or 200 Hz setting removes low frequencies from the detector signal, so bass-heavy material triggers less gain reduction while the audio passes through unchanged.

## Notes

Vari Comp is a product of Native Instruments GmbH. Windows, VST, and VST3 are trademarks of their respective owners. Version numbers and release dates listed here reflect the published release history.

<!-- m:e8c240b68a -->

