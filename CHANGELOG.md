# QuickFFSync - Changelog

## [2.0.2] - 2026-12-31
- **Fixes**:
    - Fixed trim slider thumbnail delays by requesting repaints on press/drag, cancelling stale in-flight `ffmpeg` processes, lowering per-attempt timeout to 2 seconds, and falling back to `-noaccurate_seek` on empty output or timeout (keeping QSV `nv12` / `p010le` with CPU fallback).

## [2.0.1] - 2026-12-15
- **Conversion**:
    - Increased `-probesize` (`50M`) and `-analyzeduration` (`20M`) for FFmpeg and FFprobe so containers with delayed audio or subtitle streams are detected reliably;
    - Updated the **HDR to SDR** quick filter (`zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=tonemap=mobius:desat=0,zscale=t=bt709:m=bt709:r=tv,format=yuv420p`);
    - Omitted `-hwaccel_output_format:v` when CPU `tonemap=` runs without `hwdownload` (and without an explicit `-pix_fmt:v`), allowing native 10-bit frames to reach CPU filters instead of forcing `nv12` or GPU surfaces;
    - Automatically set BT.709 / TV-range color tags (`-colorspace bt709`, `-color_primaries bt709`, `-color_trc bt709`, `-color_range tv`) when `tonemap=` is active, unless already specified in Additional Options.

## [2.0.0] - 2026-12-03
- **Rewritten in Rust**:
    - QuickFFSync has been rewritten from Python (CustomTkinter) in Rust (egui). The interface, settings and presets stay the same;
    - The release is a single `QuickFFSync.exe` instead of a folder with dozens of files, and it starts almost instantly. Help texts, fonts and the icon are embedded; the release folder holds `QuickFFSync.exe`, `presets`, `LICENSE.txt` and `THIRD-PARTY-NOTICES.txt`;
    - The window is drawn on the GPU through Vulkan, or DirectX 12 when Vulkan is not available (with Windows WARP software rendering as a fallback);
    - `qff_settings.json` and presets from 1.3.x load unchanged, and files saved by 2.0.0 can still be read by 1.3.4;
    - The "Send to" shortcut points straight at `QuickFFSync.exe`; `Send to QuickFFSync.bat` is no longer needed;
    - The Python sources (`QuickFFSync.py`, `requirements.txt`, `qff-nuitka-build.txt`) and `Send to QuickFFSync.bat` were removed from the repository; 1.3.4 stays available under the `1.3.4` tag.
- **Conversion**:
    - Progress of a trimmed conversion is measured against the trimmed range, so it now reaches 100%;
    - **Play 10s Preview** no longer freezes the window while the clip is cut;
    - On exit, only FFmpeg and FFprobe processes started by QuickFFSync are closed, not other programs' `ffmpeg.exe`;
    - The command preview keeps arguments with spaces (e.g. `-metadata title="a b"`) when the command is edited and applied;
    - Enabling **Copy** in Trimming no longer resets the audio setting to copy;
    - Loading a preset keeps its profile (e.g. `main10`) instead of resetting it, and keeps **Intelligent Constant Quality** disabled for `VP9`;
    - Kept `-hwaccel_output_format:v qsv` active for pure QSV filter chains (`vpp_qsv`, `scale_qsv`, `deinterlace_qsv`) when no CPU filters precede them;
    - Expanded shipped presets with `scale/qsv-*` (`vpp_qsv` hardware scaling/denoise presets), `vfx/superview_stretch` (nonlinear 4:3 → 16:9 GoPro SuperView stretch via `libplacebo` GLSL shader `presets/shaders/superview.glsl`), and `video/netflix_dv_p5_to_sdr` (converts Dolby Vision Profile 5 streams to BT.709 SDR via `libplacebo` with `bt.2446a` tonemapping);
    - Added `MP3 320`, `FLAC`, `ALAC`, and `WAV` audio options;
    - Stream mapping follows the input's actual streams (read with ffprobe): a simple file with one video and one audio stream gets a plain command without extra `-map` options, and the encoder always targets the main video stream, even when cover art comes first;
    - Picture-based subtitles (PGS, VobSub, DVB) are left out of MP4 / MOV outputs instead of failing the conversion;
    - MKV outputs copy subtitles as they are, keep attachments (so ASS subtitles keep their fonts) and leave out cover art.
- **Interface**:
    - Wider path fields and a more even layout of the main window;
    - The scroll bar appears only when needed, and the window never opens taller than the screen;
    - Custom presets can be organized into category subfolders and searched from the preset menu;
    - Help and `?` windows open centered on the main window and come to the front when clicked again;
    - The trim slider's frame preview no longer freezes the window, keeps the video's aspect ratio and works at any display scaling;
    - Clicking the trim slider (not a handle) moves the nearer handle;
    - At the very end of the trim slider, the frame preview shows the last frame when the audio runs longer than the video.
- **Batch Converter**:
    - Drag-and-drop now supports folders (scanned recursively) as well as individual video files;
    - Added **Save in original folder** option, right-click on **Output Folder** to open it in Explorer, and compact path display for long output folders;
    - An applied custom command now gets each file's input and output, instead of running the same command for every file;
    - Removing files during a batch no longer marks the wrong file or skips one;
    - A batch and **Play 10s Preview** can no longer run at the same time;
    - When streams are picked in the Streams window, files with a different stream layout are listed before the batch starts, with a choice to continue;
    - With no input file in the main window, the **Streams** button opens the first file of the batch list.
- **Screen Recording**:
    - **Alt+F8** / tray Start no longer starts a second recording while one is running;
    - Closing QuickFFSync during a recording now saves it instead of losing it;
    - The audio stays in sync with the video through silent stretches;
    - The default output goes to the actual Desktop folder, also when it was moved (e.g. into OneDrive);
    - Holding a hotkey no longer repeats it, and the tray icon comes back after Explorer restarts.

## [1.3.4] - 2026-08-08
- Added Windows taskbar progress for single and batch conversions;
- Added pause/resume for FFmpeg conversions: right-click **Cancel** to pause, then left-click **Resume** (or right-click again) to continue;
- Batch conversion now reports combined queue progress in the taskbar;
- Non-MKV outputs now skip attachment/data streams, use optional stream mapping, and default subtitle encoding to mov_text when no subtitle codec is specified.

## [1.3.3] - 2026-07-22
- **Screen Recording Reliability**:
    - Screen recordings are now written to numbered temporary segments;
    - FFmpeg automatically restarts in a new segment when `ddagrab` loses access after a display topology change, such as switching projection modes with **Win+P**;
    - Added a three-attempt restart limit to prevent infinite recovery loops;
    - Stopping the recording manually now joins all captured segments with FFmpeg stream copy (`-c copy`) before muxing audio, without re-encoding or quality loss;
    - Temporary segments are removed after the final recording is saved successfully and preserved if finalization fails.

## [1.3.2] - 2026-06-23
- **Default output container**: Improved automatic output file naming. When a video file with an extension outside the preserved list (`.mp4`, `.mkv`, `.mov`, `.ts`, `.m2ts`, `.webm`) is selected, the output now defaults to `.mp4` for better HEVC/AV1 compatibility. Extensions from the preserved list remain unchanged.

## [1.3.1] - 2026-06-06
- **FFmpeg Command Generation**: Resolved a crash when transcoding files with embedded cover art or thumbnails. 
    - Implemented a robust fallback that copies all secondary video streams (attached pictures) while encoding only the primary video stream (v:0);
    - Added post-processing to explicitly target encoder-specific options (preset, profile, rate control, etc.) to the primary video stream (:v:0 instead of :v), preventing compatibility errors on copied stream contexts.

## [1.3.0] - 2026-06-03
- **FFmpeg Command**: Fixed option ordering by ensuring the default stream mapping (`-map 0 -ignore_unknown`) is placed after the input file (`-i`), resolving the "Option map cannot be applied to input url" error.
- **HEVC QSV Defaults**: Changed default `Scenario` and `Tier` encoder options to `auto` to prevent HEVC QSV encoder launch failures due to hardware/driver parameter mismatches.
- **Known Issue**: `hevc_qsv` fails to initialize on new Intel Core Ultra / Arrow Lake CPUs (e.g., Core 5 Ultra 225U) with `"some encoding parameters are not supported"` even with default/auto settings (while `h264_qsv`, `vp9_qsv`, and `av1_qsv` work perfectly). This is a driver-level or FFmpeg-VPL runtime regression with no current software workaround. Use `av1_qsv` as a working alternative.

## [1.2.9] - 2026-05-12
- **Save As**: Fixed Save As dialog so the selected container extension (MP4/MKV/MOV) is applied correctly and placeholder text is not offered as the default file name.
- **Tooltip**: Cleaned up file information tooltips by filtering out verbose Chapters blocks.

## [1.2.8] - 2026-05-11
- **Maintenance**: Code cleanup and removal of redundant method definitions.

## [1.2.7] - 2026-05-10
- **Stability**: Minor bug fixes and improvements.

## [1.2.6] - 2026-05-10
- **Screen Recording**: 
    - Screen recording now captures audio (unless "Disable audio" is selected);
    - Added global hotkeys: **Alt+F8** to Start, **Alt+F9** to Stop;
    - Implemented persistent tray icon for easier recording control when minimized;
    - Added Windows balloon notifications and sound alerts for recording status;
    - Added "Open QuickFFSync" and "Exit" options to tray context menu;
    - Added double-click on tray icon to restore application window;
    - Changed behavior: application no longer automatically restores the window when recording stops.


## [1.2.5] - 2026-05-08
- **Streams Selection**: Attached pictures (cover art) are now separated from video streams;
- **UI Fix**: Fixed layout shifting in the Presets section when using custom presets with long names.

## [1.2.4] - 2026-05-07
- **Batch Converter Window**: Updated the interface with new persistent "Output Folder" selection and "Change output container" (MP4/MKV/MOV override) features;
- **Default Behavior Change**: Unlike standard FFmpeg, which only picks one track per type, the application now includes ALL streams from the source file by default (implemented `-map 0 -ignore_unknown` logic);
- **Streams Selection**: Added a new Stream Mapping window (opened via the "Streams" button in the "Additional Options" section) for manual selection of video, audio, and subtitle tracks.

## [1.2.3] - 2026-05-05
- **Encoding Fix**: Enforced UTF-8 encoding across all internal system calls (metadata retrieval, executable discovery, duration checks, etc.) to ensure stability across different regional system settings and prevent crashes with special characters;
- **Tooltip Optimization**: Metadata tooltips are now more compact (verbose tags filtered) and feature vertical screen boundary clamping to ensure they remain fully visible;
- **Improved Stability**: Added robust null-safety checks for subprocess outputs to prevent "NoneType" attribute errors during command execution.

## [1.2.2] - 2026-04-19
- The ability to stop screen recording from the system tray icon menu or using the Alt+F9 hotkey;
- Better memory management and cleaning of processes (ffmpeg.exe) after closing the program;
- Removed vfx presets that are not compatible with QSV (8bit_pixelation, glitchy_tv, vintage).

## [1.2.1] - 2026-03-31
- Code cleanup.

## [1.2.0] - 2026-03-10
- Extended input video format support: .mp4, .mkv, .avi, .mov, .flv, .wmv, .webm, .ts, .m4v, .mpg, .mpeg, .m2ts, .mts, .3gp, .ogv, .ogm, .vob, .f4v, .asf, .divx;
- Right-click **Play Output File** after a single convert to run a simplified VMAF comparison.

## [1.1.9] - 2026-03-07
Added right-click handlers for the following buttons:
- **Browse** - opens Windows Explorer in the folder where the file specified in the **Input File** field is located;
- **Save As** - opens Windows Explorer in the folder where the file specified in the **Output File** field is located;
- **FFmpeg** - opens Windows Explorer in the folder where the file specified in the **FFmpeg Path** field is located;
- **Output** - copies the full FFmpeg command to the clipboard.

## [1.1.8] - 2026-03-04
- The **Input File** field now shows a tooltip with metadata of the opened video file when hovering the mouse cursor over it;
- Text fields now support a right-click context menu for text operations (Cut / Copy / Paste / Delete / Select All);
- The **Batch Converter** window now supports drag-and-drop of multiple files directly from Windows Explorer;
- Closing the **Batch Converter** window no longer stops the conversion process (it can now be opened and closed at any time);
- Parameters from the **Add FF Options** field are now always applied, regardless of whether the **Additional Options** section is collapsed or expanded;
- Various UI/UX improvements and fixes.

## [1.1.7] - 2026-03-02
- Code cleanup and optimization + bug fixes;
- Using -filter_complex in Add FF Options automatically ignores -vf filters (simple filters / scaling / FPS / etc.);
- Added Ctrl+A handler (select all text);
- Presets: switching between built-in presets (Fast/Quality) now automatically clears filters and trimming settings from the Additional Options section;
- Additional Options: removed the "Drop thresh" button, added "Stereo out" — downmixes the audio track to 2 channels.

## [1.1.6] - 2026-02-23
- Additional Options: Save/Load buttons have been removed, as this functionality is now available via custom presets;
- Additional Options: Added H-Flip and V-Flip filter buttons (mirror video horizontally/vertically);
- UX/UI improvements for working with custom presets;
- Added Ctrl+X handler (cut text).

## [1.1.5] - 2026-02-19
- Added the ability to create custom presets;
- "Screen Record" now respects the selected FPS Mode;
- Additional Options: improved text paste handling (custom filters) regardless of the current system keyboard layout.

## [1.1.4] - 2026-01-07
- HighDPI support;
- FFmpeg Command Preview: fixed "Copy to Clipboard";
- FFmpeg Command Preview: fixed "Apply Changes".

## [1.1.3] - 2026-01-02
- UI/UX fixes.

## [1.1.2] - 2025-11-15
- UI/UX fixes and updates.

## [1.1.1] - 2025-10-28
- Additional Options: Added "Save/Load" buttons for custom filter settings;
- UI fixes.

## [1.1.0] - 2025-10-25
- Added "FPS Mode";
- Added "Cancel" for "Play 10s Preview" button;
- Added "Deshake" filter button.

## [1.0.9] - 2025-10-18
- Screen recording now respects the "Preset" parameter value;
- The clipboard is now preserved even after closing the program (for example, a copied ffmpeg command).

## [1.0.8] - 2025-10-15
- Added "Batch Convert";
- Added "Screen Record";
- Build with Python: 3.13.8 + Nuitka 2.9rc2.

## [1.0.7] - 2025-10-11
- Fixed saving of manually selected extensions (MKV, MOV);
- Build with Python: 3.13.8 + Nuitka 2.9rc1.

## [1.0.6] - 2025-10-09
- Fixed active ICQ checkbox with VP9;
- Added "About" info tab;
- Added "License" info tab;
- Build with Python: 3.13.8 + Nuitka 2.8rc16.

## [1.0.5] - 2025-10-07
- Bug fixes;
- UI improvements;
- Opus audio presets.

## [1.0.4] - 2025-10-04
- Startup UI fixes for some systems;
- Better CPU Fallback handling.

- Fixed and updated trim;
- Added new checkboxes: Copy (same as old Streamcopy) and Precise (-ss after -i):
- Added "Default" button in Encoder section (copy of Default preset):
- Presets updated;
- Some UI/UX improvements.

## [1.0.2] - 2025-10-01
- Added automatic session saving (ffmpeg path, last input directory, last output directory, codec selection, encoder settings);
- UI fixes.

## [1.0.1] - 2025-09-29
- The preview generation mechanism in the Trimming section has been updated (+CPU Fallback).

## [1.0.0] - 2025-09-29
- Initial release.
