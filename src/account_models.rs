//! Model-specific settings shared by submit, cost and rerun.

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

const VIDEO: &[&str] = &["text2video", "img2video", "character2video"];
const IMAGE: &[&str] = &["text2image", "reference2image"];
const STANDARD: &[&str] = &["16:9", "9:16", "1:1", "4:3", "3:4"];
const WIDE: &[&str] = &["16:9", "9:16", "1:1", "4:3", "3:4", "21:9"];
const ADAPTIVE: &[&str] = &["16:9", "9:16", "1:1", "4:3", "3:4", "21:9", "adaptive"];

pub struct AccountModel {
    pub task_types: &'static [&'static str],
    pub video_audio: Option<bool>,
    durations: (i64, i64),
    resolutions: &'static [&'static str],
    ratios: &'static [&'static str],
    max_samples: i64,
}

impl AccountModel {
    pub fn validate_settings(&self, id: &str, task: &str, settings: &Value) -> String {
        if settings["sample_count"].as_i64().unwrap_or(1) > self.max_samples {
            return format!("{id} allows at most {} samples", self.max_samples);
        }
        if settings["transition"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
        {
            return format!("{id} does not accept --transition");
        }
        let seconds = settings["duration"].as_i64().unwrap_or(0);
        let (min, max) = self.durations;
        if id == VIDU_20 {
            if seconds != 4 && !(task == "img2video" && seconds == 8) {
                return format!(
                    "{id} duration for {task} must be {}",
                    if task == "img2video" {
                        "4s or 8s"
                    } else {
                        "4s"
                    }
                );
            }
        } else if !(min..=max).contains(&seconds) {
            return format!("{id} duration for {task} must be {min}–{max}s");
        }
        let resolutions = if id == VIDU_20 && task == "character2video" {
            &["512", "720p"][..]
        } else {
            self.resolutions
        };
        if !resolutions.contains(&settings["resolution"].as_str().unwrap_or("")) {
            return format!(
                "{id} resolution for {task} must be one of: {}",
                resolutions.join(", ")
            );
        }
        if settings["aspect_ratio"]
            .as_str()
            .filter(|s| !s.is_empty())
            .is_some_and(|s| !self.ratios.contains(&s))
        {
            return format!(
                "{id} aspect ratio must be one of: {}",
                self.ratios.join(", ")
            );
        }
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settings_cover_ranges_without_allowing_invalid_values() {
        for (id, task, duration, resolution, ratio) in [
            (Q4_1_DRAMA, "text2video", 5, "4k", "3:4"),
            (SEEDANCE_26_FLASH, "img2video", 30, "1080p", "9:16"),
            (PIXVERSE_V7, "text2video", 60, "2k", "21:9"),
            (KLING_4, "text2video", 30, "4k", "adaptive"),
            (KLING_45, "text2video", 45, "1080p", "adaptive"),
            (MAGI_2, "character2video", 30, "1080p", "21:9"),
            (VIDU_20, "img2video", 8, "1080p", "1:1"),
            (VIDU_20, "character2video", 4, "512", "16:9"),
            (NANO_BANANA_21, "text2image", 0, "4k", "16:9"),
            (NANO_BANANA_LITE, "reference2image", 0, "1080p", "4:3"),
        ] {
            let profile = get(id).unwrap();
            let valid = json!({"duration":duration,"resolution":resolution,"aspect_ratio":ratio});
            assert_eq!(
                profile.validate_settings(id, task, &valid),
                "",
                "{id} {task}"
            );
            for (field, invalid, expected) in [
                ("duration", json!(100), "duration"),
                ("resolution", json!("8k"), "resolution"),
                ("aspect_ratio", json!("99:1"), "aspect ratio"),
            ] {
                let mut settings = valid.clone();
                settings[field] = invalid;
                assert!(
                    profile
                        .validate_settings(id, task, &settings)
                        .contains(expected),
                    "{id} {field}"
                );
            }
        }
        assert!(get(VIDU_20)
            .unwrap()
            .validate_settings(
                VIDU_20,
                "img2video",
                &json!({"duration":5,"resolution":"1080p"})
            )
            .contains("4s or 8s"));
    }
}

pub fn get(id: &str) -> Option<AccountModel> {
    let (task_types, video_audio, durations, resolutions, ratios, max_samples): (
        &[_],
        _,
        _,
        &[_],
        &[_],
        _,
    ) = match id {
        NANO_BANANA_21 => (IMAGE, None, (0, 0), &["1080p", "2k", "4k"], STANDARD, 4),
        NANO_BANANA_LITE => (IMAGE, None, (0, 0), &["1080p"], STANDARD, 4),
        PIXVERSE_V7 => (
            VIDEO,
            Some(true),
            (3, 60),
            &["480p", "720p", "1080p", "2k"],
            WIDE,
            1,
        ),
        KLING_4 => (
            VIDEO,
            Some(false),
            (3, 30),
            &["720p", "1080p", "4k"],
            ADAPTIVE,
            1,
        ),
        KLING_45 => (
            &["img2video", "text2video"],
            Some(false),
            (3, 45),
            &["1080p"],
            ADAPTIVE,
            1,
        ),
        MAGI_2 => (
            &["character2video"],
            Some(false),
            (4, 30),
            &["1080p"],
            WIDE,
            1,
        ),
        Q4_1_DRAMA => (
            VIDEO,
            Some(true),
            (4, 30),
            &["720p", "1080p", "4k"],
            STANDARD,
            4,
        ),
        SEEDANCE_26_FLASH => (VIDEO, Some(true), (4, 30), &["720p", "1080p"], STANDARD, 4),
        VIDU_20 => (
            &["character2video", "img2video"],
            Some(false),
            (4, 8),
            &["512", "720p", "1080p"],
            &["16:9", "9:16", "1:1"],
            4,
        ),
        _ => return None,
    };
    Some(AccountModel {
        task_types,
        video_audio,
        durations,
        resolutions,
        ratios,
        max_samples,
    })
}
