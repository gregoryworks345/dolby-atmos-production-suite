<h1 align="center">Dolby Atmos Production Suite - Immersive Audio Mixing Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat&labelColor=161b22" alt="Release 2026"></p>
​
<p align="center"><i>Dolby Atmos Production Suite - immersive mixing, object audio, Atmos renderer, film soundtracks</i></p>

<p align="center"><img src="./assets/cover.png" alt="Dolby Atmos Production Suite on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://gregoryworks345.github.io/dolby-atmos-production-suite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Dolby Atmos Production Suite

Dolby Atmos Production Suite is a professional audio mixing application from Dolby Laboratories for creating object-based immersive soundtracks. It provides the Atmos Renderer and panner tools used in film, television, and music production to monitor, edit, and export Atmos mixes.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909) | Windows 11 64-bit |
| CPU | Intel Core i5 quad-core | Intel Core i7 or Xeon, 8 cores |
| RAM | 16 GB | 32 GB or more |
| GPU or network | Integrated graphics | Discrete GPU, Dante or MADI interface |
| Storage | 256 GB SSD | 1 TB NVMe SSD |
| Host DAW | Pro Tools Ultimate 2020.9 | Pro Tools Ultimate with HDX or Carbon |

## Recipes

### Recipe 1: Configure the Atmos Renderer for a 7.1.4 session

Set up the renderer at the speaker layout your room actually uses.

1. Open the Dolby Atmos Renderer application and choose File > Open Session.
2. In the Output Configuration dialog, select 7.1.4 from the speaker layout drop-down.
3. Map each output channel to your audio interface under Settings > Output Routing.
4. Click Apply, then confirm meters respond on all twelve channels.

**Gotcha:** The session sample rate must match your DAW exactly, or the renderer drops to bypass and you hear no object audio.

### Recipe 2: Connect Pro Tools to the renderer over a local network

Bridge your DAW to the renderer so transport and object metadata sync.

1. Launch the Atmos Renderer on the render machine and note its IP address in the Status field.
2. In Pro Tools, open Setup > Playback Engine and enable the Atmos bridge option.
3. Create an Atmos bed track and assign it to the 7.1.2 bed output path.
4. Press Play and verify timecode and object positions appear in the renderer window.

**Gotcha:** Windows Firewall blocks the renderer port by default on first launch, so approve the private-network rule for both machines.

### Recipe 3: Pan a sound object across the ceiling

Place a mono source as a moving overhead object instead of baking it into the bed.

1. Create a mono audio track and insert the Dolby Atmos Panner on the channel.
2. Switch the panner from Bed to Object mode.
3. Drag the position dot up and back in the 3D panner view to reach the top-rear zone.
4. Draw an automation curve on the position parameters to move the object slowly.

**Gotcha:** Object mode requires a free object slot; the standard renderer caps you at 118 objects and further panners fall back to bed.

### Recipe 4: Render a master to the Atmos BWAV file

Produce a deliverable IMF-compatible Atmos master for a film handoff.

1. In the Renderer, choose File > Export > Master File.
2. Set the export format to Atmos BWAV, then pick a destination folder.
3. Set the program start timecode to match the reel's first frame.
4. Click Start and let the renderer run through the full timeline to the end marker.

**Gotcha:** The export length follows the session end marker, not the DAW timeline, so place the marker before rolling.

### Recipe 5: Import a third-party Atmos master for QC

Check a delivered Atmos file plays back correctly before you approve it.

1. Open the renderer and choose File > Import > Master File.
2. Select the .atmos master file and confirm the metadata reads correctly.
3. Route all speaker outputs and play from the start, watching the object meters.
4. Look for red object-channel warnings in the status log during playback.
​
**Gotcha:** Masters made at 48 kHz will not open if the renderer session is set to 96 kHz, so match the session rate first.

### Recipe 6: Bounce an Atmos mix to a stereo reference

Create a downmixed stereo file for client review without touching the Atmos master.

1. In Pro Tools, add a stereo track and set its input to the renderer's stereo downmix return.
2. Arm the track and confirm the renderer downmix mode is set to Stereo in its settings.
3. Record the full program from the session start to the end marker.
4. Export the recorded region as a 24-bit WAV for the review link.
​
**Gotcha:** The downmix uses the renderer's trims, so stereo checks can differ from your DAW monitor path if trims were changed.

## FAQ

### Can I run the renderer on a separate machine from Pro Tools?

Yes. The renderer is commonly hosted on a dedicated Windows machine and linked to the DAW over a local network using the Atmos bridge connection.

### Does the renderer support 9.1.6 speaker layouts?

Speaker layouts up to 9.1.6 are selectable in the Output Configuration dialog, provided your interface exposes enough physical outputs.

### What object count limit applies to a mix?

The standard renderer supports 118 object channels plus a 7.1.2 bed; the limit is fixed per session and shown in the renderer status bar.

### Can music productions be exported from the suite?

Yes. Music deliverables use the same Atmos BWAV master export, with program loudness set in the delivery spec rather than in the renderer.

## Notes

Dolby, Dolby Atmos, and the double-D symbol are trademarks of Dolby Laboratories Licensing Corporation. Dolby Atmos Production Suite is a Dolby product; Windows is a trademark of Microsoft Corporation. Feature availability and file behavior depend on the installed suite version and host DAW.

<!-- m:d5cada8f2d -->
