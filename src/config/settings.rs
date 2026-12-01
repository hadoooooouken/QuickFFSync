//! The persisted settings model. Keys, value types and key order are fixed, so
//! settings and preset files stay interchangeable with older versions.

use std::path::{Path, PathBuf};
use serde::Serialize;
use serde_json::{Map, Value};

/// `qff_settings.json` next to the executable.
pub fn settings_file() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("qff_settings.json")))
        .unwrap_or_else(|| PathBuf::from("qff_settings.json"))
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    Hevc,
    H264,
    Av1,
    Vp9,
}

impl VideoCodec {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Hevc => "hevc",
            Self::H264 => "h264",
            Self::Av1 => "av1",
            Self::Vp9 => "vp9",
        }
    }

    fn from_suffix(s: &str) -> Option<Self> {
        [Self::Hevc, Self::H264, Self::Av1, Self::Vp9]
            .into_iter()
            .find(|c| c.suffix() == s)
    }

    pub fn encoder(self) -> &'static str {
        match self {
            Self::Hevc => "hevc_qsv",
            Self::H264 => "h264_qsv",
            Self::Av1 => "av1_qsv",
            Self::Vp9 => "vp9_qsv",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Settings {
    pub ffmpeg_path: String,
    pub last_input_dir: String,
    pub last_output_dir: String,
    pub codec: VideoCodec,
    pub bitrate: String,
    pub icq_mode: bool,
    pub global_quality_level: String,
    pub audio_option: String,
    pub custom_abitrate: String,

    pub encoder_async_depth: String,
    pub encoder_preset: String,
    pub encoder_profile: String,
    pub encoder_scenario: String,
    pub encoder_threads: String,
    pub encoder_hwaccel: String,
    pub encoder_rc: String,
    pub encoder_tier: String,
    pub encoder_look_ahead_depth: String,

    pub encoder_extbrc: bool,
    pub encoder_rdo: bool,
    pub encoder_mbbrc: bool,

    pub fps_option: String,
    pub custom_fps: String,
    pub fps_mode: String,
    pub video_format_option: String,
    pub custom_video_width: String,
    pub interpolation_algo: String,

    pub trim_start: String,
    pub trim_end: String,
    pub trim_streamcopy: bool,
    pub precise_trim: bool,

    pub additional_options: String,
    pub additional_filter_options: String,
    pub additional_audio_filter_options: String,

    pub selected_preset: String,
    /// The preset dropdown's value. Written out only while `selected_preset` is
    /// "custom".
    pub custom_preset_selected: String,

    pub batch_output_folder: String,
    pub batch_same_folder: bool,
    pub batch_change_container: bool,
    pub batch_output_container: String,

    /// Always this build's version: `apply_json` ignores the stored one, so saving
    /// stamps the writer's version.
    pub version: String,
}

impl Default for Settings {
    fn default() -> Self {
        let s = |v: &str| v.to_owned();
        Self {
            ffmpeg_path: String::new(),
            last_input_dir: String::new(),
            last_output_dir: String::new(),
            codec: VideoCodec::Hevc,
            bitrate: s("6000"),
            icq_mode: true,
            global_quality_level: s("30"),
            audio_option: s("copy"),
            custom_abitrate: s("160"),

            encoder_async_depth: s("auto"),
            encoder_preset: s("medium"),
            encoder_profile: s("main"),
            encoder_scenario: s("auto"),
            encoder_threads: s("4"),
            encoder_hwaccel: s("auto"),
            encoder_rc: s("vbr"),
            encoder_tier: s("auto"),
            encoder_look_ahead_depth: s("40"),

            encoder_extbrc: true,
            encoder_rdo: true,
            encoder_mbbrc: false,

            fps_option: s("source"),
            custom_fps: s("30"),
            fps_mode: s("auto"),
            video_format_option: s("source"),
            custom_video_width: s("1920"),
            interpolation_algo: s("bicubic"),

            trim_start: s("00:00:00"),
            trim_end: s("00:00:00"),
            trim_streamcopy: false,
            precise_trim: false,

            additional_options: String::new(),
            additional_filter_options: String::new(),
            additional_audio_filter_options: String::new(),

            selected_preset: s("none"),
            custom_preset_selected: String::new(),

            batch_output_folder: String::new(),
            batch_same_folder: false,
            batch_change_container: false,
            batch_output_container: s("mp4"),

            version: s(env!("CARGO_PKG_VERSION")),
        }
    }
}

impl Settings {
    /// JSON object in the fixed key order.
    pub fn to_json(&self) -> Map<String, Value> {
        let Ok(Value::Object(mut map)) = serde_json::to_value(self) else {
            unreachable!("Settings serializes to an object");
        };
        if self.selected_preset != "custom" {
            map.insert("custom_preset_selected".to_owned(), Value::String(String::new()));
        }
        map
    }

    /// Merges the file into `self`. A missing file is not an error.
    pub fn load(&mut self, path: &Path) -> Result<(), String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        // Editors such as Notepad may have saved it with a BOM
        let text = text.trim_start_matches('\u{feff}');
        let map: Map<String, Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
        self.apply_json(&map);
        Ok(())
    }

    /// Writes `qff_settings.json` / a preset file with 4-space indentation, raw
    /// UTF-8 and CRLF line ends, matching the format written by Python 1.3.4.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut out = Vec::new();
        let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
        let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
        self.to_json().serialize(&mut ser)?;
        // Line breaks only come from the formatter: JSON strings escape them
        let text = String::from_utf8(out).expect("serde_json writes UTF-8");
        std::fs::write(path, text.replace('\n', "\r\n"))
    }

    /// Merges a settings / preset object into `self`:
    /// missing or empty keys keep the current value, except the three
    /// additional-option fields, which a preset without them clears.
    /// Unknown keys (such as `cuda_output_format` from shared presets) are ignored.
    pub fn apply_json(&mut self, map: &Map<String, Value>) {
        let text = |key: &str| match map.get(key) {
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(Value::Number(n)) => Some(n.to_string()),
            _ => None,
        };
        let flag = |key: &str| map.get(key).and_then(Value::as_bool);

        macro_rules! texts {
            ($($field:ident),* $(,)?) => {$(
                if let Some(v) = text(stringify!($field)) {
                    self.$field = v;
                }
            )*};
        }
        macro_rules! flags {
            ($($field:ident),* $(,)?) => {$(
                if let Some(v) = flag(stringify!($field)) {
                    self.$field = v;
                }
            )*};
        }

        if let Some(path) = text("ffmpeg_path")
            && Path::new(&path).exists()
        {
            self.ffmpeg_path = path;
        }
        texts!(last_input_dir, last_output_dir);
        if let Some(codec) = text("codec").as_deref().and_then(VideoCodec::from_suffix) {
            self.codec = codec;
        }
        flags!(icq_mode);
        texts!(global_quality_level, bitrate, audio_option, custom_abitrate);
        texts!(
            encoder_async_depth,
            encoder_preset,
            encoder_profile,
            encoder_scenario,
            encoder_threads,
            encoder_hwaccel,
            encoder_rc,
            encoder_tier,
            encoder_look_ahead_depth,
        );
        flags!(encoder_extbrc, encoder_rdo, encoder_mbbrc);
        texts!(
            fps_option,
            custom_fps,
            fps_mode,
            video_format_option,
            custom_video_width,
            interpolation_algo,
        );
        texts!(trim_start, trim_end);
        flags!(trim_streamcopy, precise_trim);

        self.additional_options = text("additional_options").unwrap_or_default();
        self.additional_filter_options = text("additional_filter_options").unwrap_or_default();
        self.additional_audio_filter_options =
            text("additional_audio_filter_options").unwrap_or_default();

        texts!(selected_preset, custom_preset_selected);

        if let Some(folder) = text("batch_output_folder")
            && Path::new(&folder).exists()
        {
            self.batch_output_folder = folder;
        }
        flags!(batch_same_folder, batch_change_container);
        texts!(batch_output_container);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_encoders_and_suffixes() {
        assert_eq!(VideoCodec::Hevc.encoder(), "hevc_qsv");
        assert_eq!(VideoCodec::H264.encoder(), "h264_qsv");
        assert_eq!(VideoCodec::Av1.encoder(), "av1_qsv");
        assert_eq!(VideoCodec::Vp9.encoder(), "vp9_qsv");

        for codec in [VideoCodec::Hevc, VideoCodec::H264, VideoCodec::Av1, VideoCodec::Vp9] {
            assert_eq!(VideoCodec::from_suffix(codec.suffix()), Some(codec));
        }
        assert_eq!(VideoCodec::from_suffix("unknown"), None);
    }

    #[test]
    fn json_keys_keep_exact_1_3_4_order_plus_batch_same_folder() {
        let keys: Vec<String> = Settings::default().to_json().keys().cloned().collect();
        let expected = [
            "ffmpeg_path",
            "last_input_dir",
            "last_output_dir",
            "codec",
            "bitrate",
            "icq_mode",
            "global_quality_level",
            "audio_option",
            "custom_abitrate",
            "encoder_async_depth",
            "encoder_preset",
            "encoder_profile",
            "encoder_scenario",
            "encoder_threads",
            "encoder_hwaccel",
            "encoder_rc",
            "encoder_tier",
            "encoder_look_ahead_depth",
            "encoder_extbrc",
            "encoder_rdo",
            "encoder_mbbrc",
            "fps_option",
            "custom_fps",
            "fps_mode",
            "video_format_option",
            "custom_video_width",
            "interpolation_algo",
            "trim_start",
            "trim_end",
            "trim_streamcopy",
            "precise_trim",
            "additional_options",
            "additional_filter_options",
            "additional_audio_filter_options",
            "selected_preset",
            "custom_preset_selected",
            "batch_output_folder",
            "batch_same_folder",
            "batch_change_container",
            "batch_output_container",
            "version",
        ];
        assert_eq!(keys.iter().map(String::as_str).collect::<Vec<_>>(), expected);
        let json = serde_json::to_string(&Settings::default().to_json()).unwrap();
        assert!(json.contains(r#""codec":"hevc""#));
    }

    #[test]
    fn old_json_without_batch_same_folder_defaults_to_false() {
        let mut s = Settings::default();
        let mut map = Map::new();
        map.insert("batch_output_folder".into(), Value::String(r"C:\out".into()));
        s.apply_json(&map);
        assert!(!s.batch_same_folder);

        map.insert("batch_same_folder".into(), Value::Bool(true));
        s.apply_json(&map);
        assert!(s.batch_same_folder);
    }

    #[test]
    fn unknown_keys_such_as_cuda_output_format_are_ignored() {
        let mut s = Settings::default();
        let preset: Map<String, Value> = serde_json::from_str(
            r#"{"cuda_output_format": true, "encoder_multipass": "qres", "codec": "vp9"}"#,
        )
        .unwrap();
        s.apply_json(&preset);
        assert_eq!(s.codec, VideoCodec::Vp9);
        assert!(!s.to_json().contains_key("cuda_output_format"));
        assert!(!s.to_json().contains_key("encoder_multipass"));
    }

    #[test]
    fn custom_preset_name_is_only_kept_for_custom_selection() {
        let mut s = Settings { custom_preset_selected: "mine".into(), ..Default::default() };
        assert_eq!(s.to_json()["custom_preset_selected"], "");
        s.selected_preset = "custom".into();
        assert_eq!(s.to_json()["custom_preset_selected"], "mine");
    }

    #[test]
    fn apply_merges_into_current_values() {
        let mut s = Settings {
            additional_filter_options: "hflip".into(),
            encoder_preset: "slower".into(),
            ..Default::default()
        };
        let preset: Map<String, Value> = serde_json::from_str(
            r#"{"encoder_hwaccel": "qsv", "encoder_scenario": "", "codec": "av1",
                "additional_options": "-ac 2", "encoder_extbrc": false}"#,
        )
        .unwrap();
        s.apply_json(&preset);
        assert_eq!(s.encoder_hwaccel, "qsv");
        assert_eq!(s.encoder_scenario, "auto", "empty value keeps the current one");
        assert_eq!(s.encoder_preset, "slower", "missing key keeps the current one");
        assert_eq!(s.codec, VideoCodec::Av1);
        assert!(!s.encoder_extbrc);
        assert_eq!(s.additional_options, "-ac 2");
        assert_eq!(s.additional_filter_options, "", "missing filter field is cleared");
    }

    #[test]
    fn settings_file_round_trip() {
        let file = std::env::temp_dir().join(format!("quickffsync-settings-{}.json", std::process::id()));
        let mut fresh = Settings::default();
        fresh.load(&file).expect("a missing file keeps the defaults");
        assert_eq!(fresh, Settings::default());

        // An older version's file: keys in any order, some missing
        std::fs::write(
            &file,
            r#"{"version": "1.3.4", "codec": "vp9", "last_input_dir": "D:\\clips",
                "trim_streamcopy": true, "custom_abitrate": "192"}"#,
        )
        .unwrap();
        let mut s = Settings::default();
        s.load(&file).unwrap();
        assert_eq!(s.codec, VideoCodec::Vp9);
        assert_eq!(s.last_input_dir, r"D:\clips");
        assert!(s.trim_streamcopy);
        assert_eq!(s.custom_abitrate, "192");
        assert_eq!(s.bitrate, "6000", "missing key keeps the default");
        assert_eq!(s.version, env!("CARGO_PKG_VERSION"), "saving stamps this build's version");

        s.save(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("{\r\n    \"ffmpeg_path\": \"\",\r\n"));
        let mut back = Settings::default();
        back.load(&file).unwrap();
        assert_eq!(back, s);

        std::fs::write(&file, "\u{feff}{\"bitrate\": \"7000\"}").unwrap();
        s.load(&file).unwrap();
        assert_eq!(s.bitrate, "7000", "a BOM is skipped");

        std::fs::write(&file, "not json").unwrap();
        assert!(Settings::default().load(&file).is_err());
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn round_trips_through_json() {
        let mut s = Settings { codec: VideoCodec::H264, bitrate: "8000".into(), ..Default::default() };
        s.selected_preset = "custom".into();
        s.custom_preset_selected = "x".into();
        let mut back = Settings::default();
        back.apply_json(&s.to_json());
        assert_eq!(back, s);
    }

    /// `testdata/qff_settings-1.3.4.json` matches version 1.3.4's output: non-ASCII paths,
    /// quotes, backslashes, control characters, CRLF, 4-space indent. Loading and saving it
    /// produces the same bytes apart from the version stamp and `batch_same_folder: false`.
    #[test]
    fn rewrites_a_1_3_4_file_byte_for_byte() {
        const OLD: &str = include_str!("testdata/qff_settings-1.3.4.json");
        let file = std::env::temp_dir().join(format!("quickffsync-1.3.4-{}.json", std::process::id()));
        std::fs::write(&file, OLD).unwrap();
        let mut s = Settings::default();
        s.load(&file).unwrap();
        assert_eq!(s.last_input_dir, r"D:\Видео\клипы «новые» 日本");
        assert_eq!(s.last_output_dir, r"E:\Out 🎬");
        assert_eq!(s.additional_options, "-metadata title=\"a b\" -metadata comment=\"tab\there\u{1b}\u{7f}\"");
        assert_eq!(s.additional_filter_options, r"drawtext=text='x\:y'");
        assert!(s.trim_streamcopy);
        assert_eq!(s.custom_preset_selected, "mine");

        s.save(&file).unwrap();
        let written = std::fs::read_to_string(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        let version = format!(r#""version": "{}""#, env!("CARGO_PKG_VERSION"));
        let expected = OLD
            .replace(r#""version": "1.3.4""#, &version)
            .replace(
                "\"batch_output_folder\": \"\",\r\n",
                "\"batch_output_folder\": \"\",\r\n    \"batch_same_folder\": false,\r\n",
            );
        assert_eq!(written, expected);
    }
}
