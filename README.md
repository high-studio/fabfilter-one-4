<h1 align="center">Fabfilter One 4 - Single-Oscillator Synthesizer Plugin on Windows 10/11</h1>

<p align="center"><i>Fabfilter One 4 is a focused software synthesizer built around a single oscillator and a warm, characterful filter section. It gives producers and sound designers a fast way to shape basslines, leads, and pads without wading through menus, and it slots into any VST or VST3 compatible digital audio workstation on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Fabfilter One 4 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://high-studio.github.io/fabfilter-one-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fabfilter One 4

Fabfilter One 4 is a synthesizer plugin from FabFilter, a company known for audio tools with clear interfaces and careful sound design. What sets it apart from synths that pile on oscillators and modulation sources is restraint: one oscillator, one filter, and a modulation section that covers what most electronic productions actually need. The zero-delay feedback filter design keeps the resonance sounding musical even when pushed hard, which is a common weak point in simpler synth plugins.

The plugin was built for people making electronic music inside a DAW, whether that is a full production suite or a lightweight host. On Windows it loads as a VST, VST3, or AAX plugin and appears in your DAW's instrument list alongside your other virtual instruments. It handles MIDI input from your keyboard or piano roll, responds to automation from the host, and saves its state with your project file so patches return exactly as you left them.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Any display adapter | Dedicated graphics for large sessions |
| Storage | 200 MB free space | 500 MB free space on an SSD |
| Host | VST2, VST3, or AAX compatible DAW | 64-bit DAW with MIDI learn support |

## What It Does

* Generates audio from a single oscillator with selectable waveforms and pulse width control.
* Shapes tone through a zero-delay feedback lowpass and highpass filter with resonance and drive.
* Modulates pitch, filter cutoff, and amplitude using a dedicated envelope and a tempo-syncable LFO.
* Maps hardware knobs and faders to plugin parameters through MIDI learn so you can tweak sounds by hand.
* Plays 64-step arpeggios locked to your project tempo for repeating patterns and rhythmic textures.
* Saves and recalls presets inside the plugin browser and stores patch state with your DAW project.
* Reports parameter changes to the host for automation, so filter sweeps and envelope moves can be drawn in the piano roll.

## Why It's Useful

When you are sketching an idea, a synth with too many options slows you down. Fabfilter One 4 gives you one oscillator and one filter, so the sound you hear is the sound you get, and you spend your time on notes and arrangement instead of menu diving. Producers who write bass and lead parts often reach for it because the filter stays clean and musical even at high resonance, which means fewer tweaks to keep a patch from sounding harsh.

If you play parts in by hand rather than drawing them, the MIDI learn mapping matters. You can bind a physical controller knob to filter cutoff, another to resonance, and perform a filter sweep while recording, and the host captures those moves as automation. That turns a simple one-oscillator synth into something you can perform with, not just program.

The 64-step arpeggiator is useful when you want a pattern that runs on its own. Set the step length to your project tempo, choose which notes repeat, and the plugin generates the rhythm while you adjust the filter in real time. It is a quick way to turn a held chord into a moving part without building the sequence in your DAW's editor first.

## Getting Started

1. Download the Windows installer from the FabFilter website and run it, choosing the VST3 option when the installer asks which formats to register.
2. Open your DAW and scan for new plugins, then confirm Fabfilter One 4 appears under your instrument plugins.
3. Create a new instrument track, load Fabfilter One 4, and play a few notes on your MIDI keyboard or draw notes in the piano roll to confirm sound reaches the host.
4. Click the preset browser, load a lead or bass preset, and turn the filter cutoff knob to hear how the sound changes.
5. Right-click the cutoff knob, choose MIDI learn, and turn a knob on your controller to bind it to the filter, then save the project and reopen it to confirm the mapping and patch return.

## Common Tasks

**Build a bass patch from scratch.** Start with an empty preset, set the oscillator to a saw wave, lower the pitch an octave, and bring the filter cutoff down until the low end sits under the mix. Add a short filter envelope and a touch of resonance to give the bass definition.

**Record a filter sweep as automation.** Enable Write mode in your DAW, arm the instrument track, and turn the cutoff knob by hand while the part plays. Stop recording, switch back to Read mode, and the sweep plays back exactly as performed.

**Set up a 64-step arpeggio.** Open the arpeggiator panel, choose the step length, and enter the repeating note pattern. Hold a chord on your keyboard and the plugin runs the sequence in time with the project tempo.

**Map a hardware controller to the main knobs.** Right-click the cutoff knob, choose MIDI learn, and twist the matching knob on your controller. Repeat for resonance and drive, then save the mapping so it loads with the next project.

## FAQ

### Does Fabfilter One 4 work in a DAW that only supports VST2?

Yes, the installer registers both VST2 and VST3 versions, so older hosts that only scan VST2 will still find the plugin. Choose the format your DAW supports when the installer asks.

### Can I use Fabfilter One 4 without an external MIDI keyboard?

Yes, you can draw notes directly in your DAW's piano roll and the plugin responds to that MIDI data the same way it responds to a keyboard. The arpeggiator also runs from held notes regardless of how they were entered.

### Does the arpeggiator stay in sync when I change the project tempo?

The arpeggiator follows the host tempo, so changing the BPM in your DAW updates the step timing automatically. If you move the project to a different tempo, the pattern keeps the same rhythmic relationship.

### Can I share presets with another Windows machine?

Yes, the preset browser saves patches as files you can copy to another computer and load through the same browser. Keep both machines on the same plugin version to avoid parameter mismatches.

## Notes

FabFilter and Fabfilter One are trademarks of FabFilter Software Instruments. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies. Other product names mentioned are the property of their respective owners.