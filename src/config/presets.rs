//! `presets/*.json` files and the built-in presets of the Presets section.

use std::path::{Path, PathBuf};
use serde_json::{Map, Value};
use super::settings::{Settings, VideoCodec};

/// The `presets` folder next to the executable. Falls back to `./presets` when only
/// that one exists (`cargo run`), and creates the exe-side folder otherwise.
pub fn presets_dir() -> PathBuf {
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("presets")));
    let cwd = PathBuf::from("presets");
    match beside_exe {
        Some(dir) if dir.is_dir() => dir,
        _ if cwd.is_dir() => cwd,
        Some(dir) => {
            let _ = std::fs::create_dir_all(&dir);
            dir
        }
        None => cwd,
    }
}

/// A custom preset item found on disk and displayed in `preset_menu`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetItem {
    /// Relative identifier used for loading/saving, e.g. `"vfx/old_crt_tv"`.
    pub id: String,
    /// Category / folder name, e.g. `"vfx"` (or empty for root presets).
    pub group: String,
    /// Preset name without folder prefix, e.g. `"old_crt_tv"`.
    pub name: String,
}

impl PresetItem {
    pub fn display_label(&self) -> String {
        if self.group.is_empty() {
            self.name.clone()
        } else {
            format!("{}/{}", self.group, self.name)
        }
    }
}

/// Validates and normalizes a preset identifier (`\` -> `/`).
/// Allows either `"name"` or a 1-level subfolder `"group/name"`.
pub fn normalize_name(name: &str) -> Result<String, String> {
    let normalized = name.trim().replace('\\', "/");
    if normalized.is_empty() {
        return Err("Preset name cannot be empty.".to_owned());
    }
    if normalized.contains([':', '*', '?', '"', '<', '>', '|']) {
        return Err(format!("Invalid preset name: '{name}'"));
    }
    let parts: Vec<&str> = normalized.split('/').collect();
    if parts.len() > 2 {
        return Err("Only one subfolder level is supported (e.g. 'group/name').".to_owned());
    }
    for part in &parts {
        if part.trim().is_empty() || *part == "." || *part == ".." {
            return Err(format!("Invalid preset name: '{name}'"));
        }
    }
    if parts.len() == 2 {
        let folder = parts[0];
        if folder.eq_ignore_ascii_case("shaders") || folder.starts_with('.') {
            return Err(format!("Reserved folder name: '{folder}'"));
        }
    }
    Ok(parts.join("/"))
}

fn parse_root_stem(stem: &str) -> (String, String) {
    if let Some(rest) = stem.strip_prefix('[')
        && let Some((raw_group, raw_name)) = rest.split_once(']')
    {
        let group = raw_group.trim();
        let name = raw_name.trim_start();
        if !group.is_empty() && !name.is_empty() {
            return (group.to_owned(), name.to_owned());
        }
    }
    (String::new(), stem.to_owned())
}

/// Preset items found in `dir` (both root files and 1-level subfolders),
/// sorted by group, then by name. Auxiliary folders like `shaders` are excluded.
pub fn list(dir: &Path) -> Vec<PresetItem> {
    let mut items = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return items };

    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let Some(folder_name) = p.file_name().and_then(|n| n.to_str()) else { continue };
            if folder_name.eq_ignore_ascii_case("shaders") || folder_name.starts_with('.') {
                continue;
            }
            if let Ok(sub_entries) = std::fs::read_dir(&p) {
                for sub in sub_entries.flatten() {
                    let sp = sub.path();
                    if sp.is_file()
                        && sp.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"))
                        && let Some(stem) = sp.file_stem().and_then(|s| s.to_str())
                    {
                        items.push(PresetItem {
                            id: format!("{folder_name}/{stem}"),
                            group: folder_name.to_owned(),
                            name: stem.to_owned(),
                        });
                    }
                }
            }
        } else if p.is_file()
            && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"))
            && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
        {
            let (group, name) = parse_root_stem(stem);
            items.push(PresetItem {
                id: stem.to_owned(),
                group,
                name,
            });
        }
    }

    // Grouped items come first alphabetically by group; root items (empty group) come at the end
    items.sort_by(|a, b| {
        a.group
            .is_empty()
            .cmp(&b.group.is_empty())
            .then_with(|| a.group.to_lowercase().cmp(&b.group.to_lowercase()))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.to_lowercase().cmp(&b.id.to_lowercase()))
    });
    items
}

pub fn path(dir: &Path, name: &str) -> PathBuf {
    let normalized = name.replace('\\', "/");
    let mut out = dir.to_path_buf();
    let mut parts = normalized.split('/').peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            out.push(format!("{part}.json"));
        } else {
            out.push(part);
        }
    }
    out
}

pub fn load(dir: &Path, name: &str) -> Result<Map<String, Value>, String> {
    let file = path(dir, name);
    let text = std::fs::read_to_string(&file)
        .map_err(|_| format!("Preset file not found: {}", file.display()))?;
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str(text).map_err(|e| format!("Failed to load preset: {e}"))
}

pub fn save(dir: &Path, name: &str, settings: &Settings) -> Result<(), String> {
    let clean = normalize_name(name)?;
    let file = path(dir, &clean);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create preset folder: {e}"))?;
    }
    settings.save(&file).map_err(|e| format!("Failed to save preset: {e}"))
}

pub fn delete(dir: &Path, name: &str) -> Result<(), String> {
    let file = path(dir, name);
    std::fs::remove_file(&file).map_err(|e| format!("Failed to delete preset: {e}"))?;
    if let Some(parent) = file.parent()
        && parent != dir
    {
        let _ = std::fs::remove_dir(parent);
    }
    Ok(())
}

/// Display name of a built-in preset radio value.
pub fn builtin_name(value: &str) -> &str {
    match value {
        "fhdf" => "FHD Fast",
        "fhdq" => "FHD Quality",
        "hdf" => "HD Fast",
        "hdq" => "HD Quality",
        other => other,
    }
}

/// `"none"` restores defaults; `"fhdf"`/`"fhdq"`/`"hdf"`/`"hdq"` apply the FHD/HD
/// Fast/Quality QSV profiles. Both clear filters and trimming first; the caller
/// moves `trim_end` to the probed duration afterwards. ICQ is never enabled when
/// `s.codec == VideoCodec::Vp9`.
pub fn apply_builtin(s: &mut Settings, value: &str) {
    s.additional_options.clear();
    s.additional_filter_options.clear();
    s.additional_audio_filter_options.clear();
    s.trim_start = "00:00:00".to_owned();
    s.trim_end = "00:00:00".to_owned();
    s.trim_streamcopy = false;
    s.precise_trim = false;

    let set = |field: &mut String, v: &str| *field = v.to_owned();
    if value == "none" {
        let d = Settings::default();
        s.bitrate = d.bitrate;
        s.icq_mode = s.codec != VideoCodec::Vp9;
        s.global_quality_level = d.global_quality_level;
        s.audio_option = d.audio_option;
        s.custom_abitrate = d.custom_abitrate;

        s.encoder_threads = d.encoder_threads;
        s.encoder_hwaccel = d.encoder_hwaccel;
        s.encoder_preset = d.encoder_preset;
        s.encoder_scenario = d.encoder_scenario;
        set(&mut s.encoder_profile, "auto");
        s.encoder_tier = d.encoder_tier;
        s.encoder_rc = d.encoder_rc;

        s.encoder_rdo = d.encoder_rdo;
        s.encoder_mbbrc = d.encoder_mbbrc;
        s.encoder_extbrc = d.encoder_extbrc;
        s.encoder_look_ahead_depth = d.encoder_look_ahead_depth;

        s.fps_option = d.fps_option;
        s.custom_fps = d.custom_fps;
        s.video_format_option = d.video_format_option;
        s.custom_video_width = d.custom_video_width;
        s.interpolation_algo = d.interpolation_algo;
        set(&mut s.selected_preset, "none");
        return;
    }

    // (bitrate, quality, width, interpolation, encoder preset, quality profile)
    let (bitrate, quality, width, algo, preset, hq) = match value {
        "fhdf" => ("6000", "30", "1920", "bicubic", "medium", false),
        "fhdq" => ("8000", "27", "1920", "spline", "slower", true),
        "hdf" => ("5000", "30", "1280", "bicubic", "medium", false),
        "hdq" => ("6000", "27", "1280", "spline", "slower", true),
        _ => return,
    };
    set(&mut s.bitrate, bitrate);
    s.icq_mode = s.codec != VideoCodec::Vp9;
    set(&mut s.global_quality_level, quality);
    set(&mut s.video_format_option, width);
    set(&mut s.interpolation_algo, algo);

    set(&mut s.encoder_preset, preset);
    set(&mut s.encoder_scenario, "archive");
    set(&mut s.encoder_tier, "high");
    set(&mut s.encoder_rc, "vbr");

    s.encoder_rdo = hq;
    s.encoder_mbbrc = false;
    s.encoder_extbrc = hq;
    set(&mut s.encoder_look_ahead_depth, if hq { "40" } else { "auto" });

    set(&mut s.audio_option, "aac_160k");
    set(&mut s.selected_preset, value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_presets_have_fixed_qsv_values() {
        let mut s = Settings { additional_options: "-ss 1".into(), ..Default::default() };
        apply_builtin(&mut s, "hdq");
        assert_eq!(s.bitrate, "6000");
        assert!(s.icq_mode);
        assert_eq!(s.global_quality_level, "27");
        assert_eq!(s.video_format_option, "1280");
        assert_eq!(s.interpolation_algo, "spline");
        assert_eq!(s.encoder_preset, "slower");
        assert_eq!(s.encoder_scenario, "archive");
        assert_eq!(s.encoder_tier, "high");
        assert_eq!(s.encoder_rc, "vbr");
        assert!(s.encoder_rdo);
        assert!(!s.encoder_mbbrc);
        assert!(s.encoder_extbrc);
        assert_eq!(s.encoder_look_ahead_depth, "40");
        assert_eq!(s.audio_option, "aac_160k");
        assert_eq!(s.selected_preset, "hdq");
        assert!(s.additional_options.is_empty());

        apply_builtin(&mut s, "fhdf");
        assert_eq!(s.video_format_option, "1920");
        assert_eq!(s.encoder_preset, "medium");
        assert!(!s.encoder_rdo);
        assert!(!s.encoder_extbrc);
        assert_eq!(s.encoder_look_ahead_depth, "auto");

        apply_builtin(&mut s, "none");
        assert_eq!(s.encoder_preset, "medium");
        assert_eq!(s.encoder_hwaccel, "auto");
        assert_eq!(s.encoder_threads, "4");
        assert_eq!(s.encoder_profile, "auto");
        assert!(s.encoder_rdo);
        assert!(s.encoder_extbrc);
        assert!(!s.encoder_mbbrc);
        assert_eq!(s.encoder_look_ahead_depth, "40");
        assert_eq!(s.video_format_option, "source");
        assert_eq!(s.selected_preset, "none");
    }

    #[test]
    fn builtin_presets_keep_icq_disabled_for_vp9() {
        for preset in ["none", "fhdf", "fhdq", "hdf", "hdq"] {
            let mut s = Settings { codec: VideoCodec::Vp9, icq_mode: true, ..Default::default() };
            apply_builtin(&mut s, preset);
            assert!(!s.icq_mode, "VP9 must keep icq_mode disabled for preset {preset}");
        }
    }

    #[test]
    fn save_load_delete_round_trip() {
        let dir = std::env::temp_dir().join(format!("quickffsync-presets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let s = Settings { bitrate: "1234".into(), ..Default::default() };
        save(&dir, "test", &s).unwrap();
        let text = std::fs::read_to_string(path(&dir, "test")).unwrap();
        assert!(text.starts_with("{\r\n    \"ffmpeg_path\""));
        assert_eq!(list(&dir), [PresetItem { id: "test".into(), group: String::new(), name: "test".into() }]);
        assert_eq!(load(&dir, "test").unwrap()["bitrate"], "1234");
        delete(&dir, "test").unwrap();
        assert!(list(&dir).is_empty());

        // Subfolder round trip + empty subfolder cleanup
        save(&dir, r"vfx\test_vfx", &s).unwrap();
        assert_eq!(list(&dir), [PresetItem { id: "vfx/test_vfx".into(), group: "vfx".into(), name: "test_vfx".into() }]);
        assert_eq!(load(&dir, "vfx/test_vfx").unwrap()["bitrate"], "1234");
        delete(&dir, "vfx/test_vfx").unwrap();
        assert!(list(&dir).is_empty());
        assert!(!dir.join("vfx").exists(), "empty subfolder should be removed on delete");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_supports_root_group_tags_and_excludes_shaders() {
        let dir = std::env::temp_dir().join(format!("quickffsync-presets-groups-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("shaders")).unwrap();
        std::fs::write(dir.join("shaders").join("ignored.json"), "{}").unwrap();
        std::fs::write(dir.join("[tools] custom_tool.json"), "{}").unwrap();
        std::fs::write(dir.join("plain.json"), "{}").unwrap();
        let items = list(&dir);
        assert_eq!(
            items,
            [
                PresetItem { id: "[tools] custom_tool".into(), group: "tools".into(), name: "custom_tool".into() },
                PresetItem { id: "plain".into(), group: String::new(), name: "plain".into() },
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalize_and_root_tag_edge_cases() {
        assert_eq!(normalize_name(r" vfx\custom ").unwrap(), "vfx/custom");
        assert!(normalize_name("").is_err());
        assert!(normalize_name("../escape").is_err());
        assert!(normalize_name("a/b/c").is_err());
        assert!(normalize_name("shaders/foo").is_err());
        assert!(normalize_name(".hidden/foo").is_err());
        assert!(normalize_name("vfx/").is_err());
        assert!(normalize_name("C:/evil").is_err());

        assert_eq!(parse_root_stem("[vfx] cool"), ("vfx".into(), "cool".into()));
        assert_eq!(parse_root_stem("[vfx]"), (String::new(), "[vfx]".into()));
        assert_eq!(parse_root_stem("[] cool"), (String::new(), "[] cool".into()));
    }

    /// Every shipped preset in `presets/` loads and applies cleanly (`version` is not
    /// overwritten, empty strings keep defaults, no stale `cuda_output_format` remains),
    /// and builds a valid FFmpeg command.
    #[test]
    fn shipped_presets_apply_every_value() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("presets");
        let items = list(&dir);
        assert!(items.len() >= 24, "expected expanded shipped presets, found {}", items.len());
        assert!(items.iter().all(|i| i.group != "shaders"), "shaders folder must be excluded from preset items");
        assert!(items.iter().any(|i| i.id == "vfx/superview_stretch"), "vfx/superview_stretch preset must be present");
        let shader_path = dir.join("shaders").join("superview.glsl");
        assert!(shader_path.is_file(), "superview.glsl must exist in presets/shaders");

        let job = crate::core::command::Job {
            ffmpeg: "ffmpeg",
            input: "in.mp4",
            output: "out.mp4",
            additional_enabled: false,
            streams: None,
        };
        for item in items {
            let preset = load(&dir, &item.id).unwrap_or_else(|e| panic!("{}: {e}", item.id));
            assert!(
                !preset.contains_key("cuda_output_format"),
                "{} still carries stale cuda_output_format",
                item.id
            );
            let mut s = Settings::default();
            s.apply_json(&preset);
            let applied = s.to_json();
            for (key, value) in &preset {
                let expected = match value {
                    _ if matches!(
                        key.as_str(),
                        "version" | "ffmpeg_path" | "batch_output_folder" | "batch_same_folder"
                    ) => continue,
                    Value::String(v) if v.is_empty() => continue,
                    Value::Number(n) => Value::String(n.to_string()),
                    v => v.clone(),
                };
                assert_eq!(applied.get(key), Some(&expected), "{}: {key}", item.id);
            }
            let cmd = crate::core::command::build(&s, &job)
                .unwrap_or_else(|e| panic!("{}: command build failed: {e}", item.id));
            assert!(!cmd.is_empty());
        }
    }
}
