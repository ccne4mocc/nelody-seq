//! User-global settings stored outside the DAW project: theme, host scale and MIDI export folder.
//! nice-plug persists musical parameters and `#[persist]` fields with the project itself.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

static LAST_WRITE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

const DEBOUNCE_MS: u64 = 750;

#[derive(Serialize, Deserialize, Default)]
pub(crate) struct GlobalSettings {
    /// Index into `Theme`. Absent or out of range falls back to the host default.
    pub theme: Option<usize>,
    /// Editor scale factor as the host reports it; `None` means "follow the system".
    pub scale: Option<f32>,
    /// Last folder used for MIDI export. `None` means the per-user default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi_dir: Option<String>,
    /// Suppress panel slides and drawing tweens. `None` follows the default (motion on).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reduce_motion: Option<bool>,
    /// Show the four-LFO rack and let LFO links modulate. `None` follows the default (off).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lfo_ui: Option<bool>,
    /// Whole-editor scale preset: 60, 70, 80, 90 or 100 percent. `None` follows 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_scale: Option<u32>,
}

/// Editor scale presets. 100% is the maximum; values outside the set fall back to 100.
pub(crate) const UI_SCALES: [u32; 5] = [60, 70, 80, 90, 100];

pub(crate) fn ui_scale_percent(value: Option<u32>) -> u32 {
    value.filter(|v| UI_SCALES.contains(v)).unwrap_or(100)
}

fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    Some(base?.join("nelody-seq").join("settings.json"))
}

pub(crate) fn config_path_display() -> String {
    config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "unavailable (no HOME/XDG_CONFIG_HOME)".to_string())
}

/// Writable per-user folder for MIDI exports. Existing versions defaulted to the host process
/// working directory, which can be a read-only install folder such as `C:\Program Files\...`.
/// Without an absolute home folder there is no writable user space, so the system temp folder is
/// the last resort.
pub(crate) fn default_midi_dir() -> PathBuf {
    default_midi_dir_for_home(user_home())
}

pub(crate) fn temp_midi_dir() -> PathBuf {
    std::env::temp_dir().join(env!("CARGO_PKG_NAME"))
}

fn default_midi_dir_for_home(home: Option<PathBuf>) -> PathBuf {
    midi_dir_for_home(home).unwrap_or_else(temp_midi_dir)
}

pub(crate) fn user_home() -> Option<PathBuf> {
    #[cfg(windows)]
    let home = std::env::var_os("USERPROFILE");
    #[cfg(not(windows))]
    let home = std::env::var_os("HOME");
    home.map(PathBuf::from)
        .filter(|h| !h.as_os_str().is_empty() && h.is_absolute())
}

fn midi_dir_for_home(home: Option<PathBuf>) -> Option<PathBuf> {
    home.filter(|h| !h.as_os_str().is_empty() && h.is_absolute())
        .map(|h| h.join("Music").join(env!("CARGO_PKG_NAME")))
}

pub(crate) fn load() -> GlobalSettings {
    config_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save(settings: &GlobalSettings) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    if now.saturating_sub(LAST_WRITE.load(std::sync::atomic::Ordering::Relaxed)) < DEBOUNCE_MS {
        return;
    }
    LAST_WRITE.store(now, std::sync::atomic::Ordering::Relaxed);
    let path = match config_path() {
        Some(path) => path,
        None => return,
    };
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        // Write a unique temporary file and rename it over the target. Two open editors can then
        // never interleave a half-written settings.json, and a reader sees the old or new file.
        static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = path.with_file_name(format!(
            "{}.{}.{}.tmp",
            path.file_name().and_then(|name| name.to_str()).unwrap_or("settings.json"),
            std::process::id(),
            seq
        ));
        if std::fs::write(&tmp, &json).is_ok() {
            if std::fs::rename(&tmp, &path).is_err() {
                // Keep the last settings even on filesystems where rename-over-existing fails.
                let _ = std::fs::write(&path, json);
                let _ = std::fs::remove_file(&tmp);
            }
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

pub(crate) fn save_now(settings: &GlobalSettings) {
    LAST_WRITE.store(0, std::sync::atomic::Ordering::Relaxed);
    save(settings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme as PluginTheme;
    use nice_plug::prelude::Enum;

    #[test]
    fn settings_round_trip_through_json() {
        let s = GlobalSettings {
            theme: Some(2),
            scale: Some(1.25),
            midi_dir: None,
            reduce_motion: None,
            lfo_ui: None,
            ui_scale: None,
        };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, r#"{"theme":2,"scale":1.25}"#);
        let back: GlobalSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.theme, Some(2));
        assert_eq!(back.scale, Some(1.25));
        assert_eq!(back.midi_dir, None);
        assert_eq!(back.reduce_motion, None);
        let motion: GlobalSettings = serde_json::from_str(r#"{"reduce_motion":true}"#).unwrap();
        assert_eq!(motion.reduce_motion, Some(true));
        let lfo: GlobalSettings = serde_json::from_str(r#"{"lfo_ui":true,"ui_scale":80}"#).unwrap();
        assert_eq!(lfo.lfo_ui, Some(true));
        assert_eq!(lfo.ui_scale, Some(80));
        // 120% is no longer offered; a stale or hand-edited value falls back to 100.
        assert_eq!(ui_scale_percent(Some(60)), 60);
        assert_eq!(ui_scale_percent(Some(70)), 70);
        assert_eq!(ui_scale_percent(Some(80)), 80);
        assert_eq!(ui_scale_percent(Some(90)), 90);
        assert_eq!(ui_scale_percent(Some(100)), 100);
        assert_eq!(ui_scale_percent(Some(120)), 100);
        assert_eq!(ui_scale_percent(None), 100);
        assert_eq!(
            serde_json::from_str::<GlobalSettings>(r#"{"theme":0,"sequencer_scale":1}"#)
                .unwrap()
                .theme,
            Some(0)
        );
    }

    #[test]
    fn missing_and_corrupt_files_fall_back_to_defaults() {
        assert_eq!(
            serde_json::from_str::<GlobalSettings>("{}").unwrap().theme,
            None
        );
        assert_eq!(
            serde_json::from_str::<GlobalSettings>(r#"{"theme":1,"who":42}"#)
                .unwrap()
                .theme,
            Some(1)
        );
        assert!(serde_json::from_str::<GlobalSettings>("not json").is_err());
        assert_eq!(GlobalSettings::default().theme, None);
    }

    #[test]
    fn an_out_of_range_theme_cannot_panic() {
        assert_eq!(PluginTheme::from_index(9), PluginTheme::Sketchbook);
        assert_eq!(PluginTheme::from_index(0), PluginTheme::Sketchbook);
    }

    #[test]
    fn config_path_is_exactly_the_expected_file_under_the_config_home() {
        let Some(path) = config_path() else { return };
        let expected_home: Option<PathBuf> = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
        let Some(home) = expected_home else { return };
        assert_eq!(path, home.join("nelody-seq").join("settings.json"));
    }

    #[test]
    fn the_default_midi_folder_is_user_space_and_plugin_specific() {
        let home = std::env::temp_dir().join("home").join("user");
        assert_eq!(
            midi_dir_for_home(Some(home.clone())),
            Some(home.join("Music").join(env!("CARGO_PKG_NAME")))
        );
        assert_eq!(midi_dir_for_home(None), None);
        assert_eq!(midi_dir_for_home(Some(PathBuf::new())), None);
        assert_eq!(midi_dir_for_home(Some(PathBuf::from("relative"))), None);
    }

    #[test]
    fn the_default_midi_folder_falls_back_to_temp_without_a_home() {
        assert_eq!(default_midi_dir_for_home(None), temp_midi_dir());
        assert_eq!(
            default_midi_dir_for_home(Some(PathBuf::from("relative"))),
            temp_midi_dir()
        );
    }

    #[test]
    fn an_existing_settings_value_keeps_its_export_folder() {
        let json = r#"{"theme":2,"scale":1.0,"midi_dir":"C:\\Users\\user\\Music\\nelody-seq"}"#;
        let mut settings: GlobalSettings = serde_json::from_str(json).unwrap();
        assert_eq!(
            settings.midi_dir.as_deref(),
            Some(r"C:\Users\user\Music\nelody-seq")
        );
        settings.theme = Some(1);
        let round_tripped = serde_json::to_string(&settings).unwrap();
        let back: GlobalSettings = serde_json::from_str(&round_tripped).unwrap();
        assert_eq!(back.theme, Some(1));
        assert_eq!(
            back.midi_dir.as_deref(),
            Some(r"C:\Users\user\Music\nelody-seq")
        );

        let custom = String::from(r"D:\Exports\nelody");
        let with_custom = GlobalSettings {
            midi_dir: Some(custom.clone()),
            ..GlobalSettings::default()
        };
        let back: GlobalSettings =
            serde_json::from_str(&serde_json::to_string(&with_custom).unwrap()).unwrap();
        assert_eq!(back.midi_dir, Some(custom));
    }
}
