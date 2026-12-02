![Version](https://img.shields.io/github/v/release/hadoooooouken/QuickFFSync?color=blue&label=Version) [![License](https://img.shields.io/badge/License-MIT%20Modified-green)](LICENSE) ![Platform](https://img.shields.io/badge/Platform-Windows-0078D4?logo=windows&logoColor=white) ![Rust](https://img.shields.io/badge/Rust-egui%20%2B%20wgpu-B7410E?logo=rust&logoColor=white) ![Intel](https://img.shields.io/badge/Intel-QSV-0071C5?logo=intel&logoColor=white)

![qff-mainwindow_start](screenshots/qff-mainwindow_start.png)

# QuickFFSync 🚀

A GUI application for **FFmpeg** with **Intel Quick Sync hardware encoding** (HEVC / H.264 / AV1 / VP9).  
It provides a simple dark-themed interface in a single portable executable (no Python or installer required) with drag-and-drop support, presets, trimming, previews, and advanced encoder/audio/FPS options – no need to manually write FFmpeg commands.

---

## Features

- **Drag and drop** video files into the window
- **Codec support:** HEVC (H.265), H.264, AV1, VP9 via Intel Quick Sync
- **Bitrate mode** or **Intelligent Constant Quality (ICQ) mode**
- **Audio settings:** disable, copy, AAC (96k / 160k / 256k), Opus (96 / 160 / 256), MP3 320, FLAC, ALAC, WAV, or custom
- **Advanced encoder options:**
  - Async Depth, Threads, Presets
  - Profiles (main, main10, baseline, high, etc.)
  - Scenarios (archive, livestreaming, videoconference, etc.)
  - Rate-control (VBR, CBR)
  - QSV-specific toggles: RDO, MBBRC, Extended BRC, Look Ahead Depth
- **FPS and scaling settings**
  - Change FPS (source, 60, 50, 30, 23.976, custom)
  - Resize to HD/FHD/QHD/4K/Custom width
  - Interpolation algorithms (bilinear, bicubic, neighbor, area, lanczos, spline)
- **Additional options**
  - Visual trimming with interactive slider and thumbnail preview
  - Streamcopy mode
  - Add custom FFmpeg options
  - Video filters (speed control, sharpness, saturation, denoise, HDR→SDR, crop, etc.)
  - Audio filters (atempo, loudnorm, volume, etc.)
- **Presets system** for quick configuration (FHD Fast, FHD Quality, HD Fast, HD Quality, plus searchable custom presets)
- **10-second preview** encoding with current settings
- **Estimated output size** (bitrate mode only)
- **Built-in player buttons:** Play Input, Play Preview, Play Output
- **Command preview** – shows full FFmpeg command, editable, copyable
- **Real-time progress tracking** during conversion
- **Batch Conversion:** Process multiple video files in one go with the same settings - perfect for converting entire folders of videos.
- **Screen Recording:** Record your screen directly with Quick Sync encoding and capture Windows system audio - choose frame rate, audio codec, and quality settings.

![qff-mainwindow_start](screenshots/qff-mainwindow_settings.png)

---

## Getting Started

### Prerequisites

To use QuickFFSync, you will need:

* **Windows Operating System:** The application is built for Windows 10/11.
* **FFmpeg:** You need to have FFmpeg installed on your system and its executable (`ffmpeg.exe`) accessible in your system's PATH, or specify its path within the application.
FFmpeg Windows builds links: [Windows builds from gyan.dev](https://www.gyan.dev/ffmpeg/builds/) or [Windows builds by BtbN](https://github.com/BtbN/FFmpeg-Builds/releases)
* **Intel CPU or Arc GPU with Quick Sync:** For hardware-accelerated encoding, an Intel processor or Arc GPU with Quick Sync Video technology is required. Ensure you have the latest Intel graphics drivers installed.

### Installation

#### 1. Download the Executable (Recommended) 🚀

The easiest way to get started is to download the latest release executable (`.exe`) from the [Releases](https://github.com/hadoooooouken/QuickFFSync/releases) page.

1.  Go to the [Releases](https://github.com/hadoooooouken/QuickFFSync/releases) section of this repository.
2.  Download the release archive and extract it to any folder.
3.  Run `QuickFFSync.exe`. It is a single executable with no installer; `qff_settings.json` is created next to it, and the `presets` folder beside it holds the presets. Put `ffmpeg.exe` and `ffprobe.exe` in the same folder (or on `PATH`) and they are found automatically.

Settings and preset files are shared with QuickFFSync 1.3.x, so an existing `qff_settings.json` and `presets` folder can be copied over.

#### 2. Run from Source (For Developers) 🔧

Requires [Rust](https://rustup.rs/) 1.95 or newer with the MSVC toolchain (Visual Studio Build Tools).

1.  **Clone the repository:**
    ```
    git clone https://github.com/hadoooooouken/QuickFFSync.git
    cd QuickFFSync
    ```
2.  **Build and run:**
    ```
    cargo run --release
    ```
3.  **Run the tests:**
    ```
    cargo test
    ```

### Building a Release (For Developers) 🔧

```
powershell -ExecutionPolicy Bypass -File build-release.ps1
```

This builds `target\release\quickffsync.exe` (size-optimised: LTO, `opt-level = "z"`, stripped, about 8.5 MB) and packs `dist\QuickFFSync-<version>\` (`QuickFFSync.exe`, `presets`, `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt`) plus `dist\QuickFFSync-<version>_no_ffmpeg.zip`. The icon, version information, fonts and help texts are embedded in the executable.

`THIRD-PARTY-NOTICES.txt` (the licenses of the fonts and Rust crates inside the executable) is generated by [cargo-about](https://github.com/EmbarkStudios/cargo-about) from `about.toml` and `about.hbs`. Install it once with `cargo install --locked cargo-about --features cli`.

Add `-Upx` (and `-UpxPath <path to upx.exe>` if UPX is not on `PATH`) to compress the executable with [UPX](https://upx.github.io/) to about 2.9 MB. The packed executable starts about 0.25 s slower, and some antivirus scanners flag UPX-packed files.

---

## Usage 🎥

1.  **Launch the application:** Run `QuickFFSync.exe`.
2.  **Select Input File:** Click the "Browse" button or drag and drop your video file into the designated area.
3.  **Specify Output File:** Click "Save As" to choose where to save your processed video.
4.  **Configure Options:**
    * **Video Codec:** Select HEVC, H.264, AV1, or VP9.
    * **Quality/Bitrate:** Choose between Intelligent Constant Quality or traditional bitrate mode.
    * **Trim Video:** Use the visual slider or enter start/end times in `HH:MM:SS` format.
    * **Audio Settings:** Configure audio codec and bitrate.
    * **Advanced Options:** Access encoder settings, FPS/scaling, and additional filters.
5.  **Preview:** Click "Play 10s Preview" to test your settings before full conversion.
6.  **Start Processing:** Click the "Convert" button to begin the video encoding.
7.  **Monitor Progress:** Watch real-time progress and FFmpeg output in the interface.

---

## Easy Access via Windows "Send to" Context Menu 📁

![sendto](screenshots/sendto.png)

1. Press **Win+R**, type:
   ```
   %APPDATA%\Microsoft\Windows\SendTo
   ```
2. Create a shortcut to `QuickFFSync.exe` in this folder (right-drag `QuickFFSync.exe` into it and choose **Create shortcuts here**).
3. You can rename the shortcut, e.g. to `QuickFFSync`; it shows QuickFFSync's icon.

The file you right-click is opened as the Input File. The shortcut points straight at the executable: no batch file and no console window are needed (the `Send to QuickFFSync.bat` script of 1.3.x is no longer required).

---

## Contributing

If you have a suggestion that would make this better, you can simply open an issue with the tag "enhancement" or "bug".

## Notes

- This app is designed for Intel CPUs that support **Quick Sync hardware encoding**
- For NVIDIA GPUs, consider using [nvencFFX](https://github.com/hadoooooouken/nvencFFX).
- For AMD GPUs, consider using [RedFFmpegatron](https://github.com/hadoooooouken/RedFFmpegatron).
- The tool is intended for Windows only.

## License

QuickFFSync is licensed under the MIT License — Modified for QuickFFSync.

© 2026 hadouken

You are free to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of this software, **provided that**:

1. The above copyright notice and this permission notice are included in
   all copies or substantial portions of the software.
2. Any public fork, mirror, or redistribution must include a clear reference
   to the original repository: https://github.com/hadoooooouken/QuickFFSync
3. The name "QuickFFSync", "hadouken", or "hadoooooouken" may not be used to
   endorse or promote derivative products without explicit written permission.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.

The release packages include FFmpeg binaries built by BtbN
https://github.com/BtbN/FFmpeg-Builds,
which are based on the official FFmpeg project and licensed under GPLv2/LGPLv2.1.
See included license files in the release archives.
