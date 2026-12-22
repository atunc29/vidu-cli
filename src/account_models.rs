//! Narrow CLI presets for Vidu account models. The account service controls access and pricing.

use serde_json::Value;

pub const NANO_BANANA_21: &str = "3.2_fast_m_2_1";
pub const PIXVERSE_V7: &str = "pixverse-v7";
pub const KLING_4: &str = "kling-4.0";
pub const MAGI_2: &str = "magi-2";
pub const Q4_1_DRAMA: &str = "viduq4.1-drama-std";
pub const SEEDANCE_26_FLASH: &str = "viduq4.1-drama-fast";
pub const KLING_45: &str = "kling-4.5";
pub const VIDU_20: &str = "2.0";
pub const NANO_BANANA_LITE: &str = "3.2_lite_m";

struct Preset {
    duration: i64,
    resolution: &'static str,
    aspect_ratio: &'static str,
}

pub struct AccountModel {
    pub task_types: &'static [&'static str],
    pub video_audio: Option<bool>,
    presets: &'static [Preset],
}

impl AccountModel {
    pub fn validate_settings(&self, id: &str, settings: &Value) -> String {
        if settings["sample_count"].as_i64().unwrap_or(1) != 1 {
            return format!("{id} currently supports one sample in this CLI");
        }
        if settings["use_trial"] == true {
            return format!("{id} does not have a verified CLI trial preset");
        }
        if settings["codec"]
            .as_str()
            .is_some_and(|codec| codec != "h265")
            || settings["movement_amplitude"]
                .as_str()
                .is_some_and(|mode| !["", "auto"].contains(&mode))
        {
            return format!("{id} currently requires h265 and default movement settings");
        }
        if settings["transition"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
        {
            return format!("{id} currently requires omitting --transition");
        }
        if let Some(expected_audio) = self.video_audio {
            if settings["with_audio"].as_bool().unwrap_or(false) != expected_audio {
                return format!("{id} currently requires --with-audio={expected_audio}");
            }
        }
        if self.presets.iter().any(|preset| {
            settings["duration"].as_i64().unwrap_or(0) == preset.duration
                && settings["resolution"].as_str() == Some(preset.resolution)
                && settings["aspect_ratio"].as_str() == Some(preset.aspect_ratio)
        }) {
            return String::new();
        }
        let supported = self
            .presets
            .iter()
            .map(|p| format!("{}s / {} / {}", p.duration, p.resolution, p.aspect_ratio))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{id} currently supports these CLI presets: {supported}")
    }
}

pub fn get(id: &str) -> Option<AccountModel> {
    let (task_types, video_audio, presets): (&[_], _, &[_]) = match id {
        NANO_BANANA_21 => (
            &["reference2image"][..],
            None,
            &[Preset {
                duration: 0,
                resolution: "1080p",
                aspect_ratio: "9:16",
            }],
        ),
        PIXVERSE_V7 => (
            &["character2video"][..],
            Some(true),
            &[Preset {
                duration: 5,
                resolution: "480p",
                aspect_ratio: "16:9",
            }],
        ),
        KLING_4 => (
            &["character2video"][..],
            Some(false),
            &[Preset {
                duration: 5,
                resolution: "720p",
                aspect_ratio: "16:9",
            }],
        ),
        MAGI_2 => (
            &["character2video"][..],
            Some(false),
            &[
                Preset {
                    duration: 5,
                    resolution: "1080p",
                    aspect_ratio: "16:9",
                },
                Preset {
                    duration: 10,
                    resolution: "1080p",
                    aspect_ratio: "9:16",
                },
            ],
        ),
        Q4_1_DRAMA => (
            &["character2video"][..],
            Some(true),
            &[Preset {
                duration: 30,
                resolution: "720p",
                aspect_ratio: "16:9",
            }],
        ),
        SEEDANCE_26_FLASH => (
            &["character2video", "img2video", "text2video"],
            Some(true),
            &[Preset {
                duration: 5,
                resolution: "720p",
                aspect_ratio: "16:9",
            }],
        ),
        KLING_45 => (
            &["img2video", "text2video"],
            Some(false),
            &[Preset {
                duration: 5,
                resolution: "1080p",
                aspect_ratio: "16:9",
            }],
        ),
        VIDU_20 => (
            &["character2video", "img2video"],
            Some(false),
            &[Preset {
                duration: 4,
                resolution: "720p",
                aspect_ratio: "16:9",
            }],
        ),
        NANO_BANANA_LITE => (
            &["reference2image", "text2image"],
            None,
            &[Preset {
                duration: 0,
                resolution: "1080p",
                aspect_ratio: "16:9",
            }],
        ),
        _ => return None,
    };
    Some(AccountModel {
        task_types,
        video_audio,
        presets,
    })
}
