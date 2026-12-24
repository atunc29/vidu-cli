//! Additional fork image profiles shared by submit, cost and rerun.

use serde_json::Value;

pub const NANO_BANANA_21: &str = "3.2_fast_m_2_1";
pub const NANO_BANANA_LITE: &str = "3.2_lite_m";

const IMAGE: &[&str] = &["text2image", "reference2image"];
const STANDARD: &[&str] = &["16:9", "9:16", "1:1", "4:3", "3:4"];

pub struct AccountModel {
    pub task_types: &'static [&'static str],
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
        if !(min..=max).contains(&seconds) {
            return format!("{id} duration for {task} must be {min}–{max}s");
        }
        if !self
            .resolutions
            .contains(&settings["resolution"].as_str().unwrap_or(""))
        {
            return format!(
                "{id} resolution for {task} must be one of: {}",
                self.resolutions.join(", ")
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
    }
}

pub fn get(id: &str) -> Option<AccountModel> {
    let (durations, resolutions, max_samples): (_, &[_], _) = match id {
        NANO_BANANA_21 => ((0, 0), &["1080p", "2k", "4k"], 4),
        NANO_BANANA_LITE => ((0, 0), &["1080p"], 4),
        _ => return None,
    };
    Some(AccountModel {
        task_types: IMAGE,
        durations,
        resolutions,
        ratios: STANDARD,
        max_samples,
    })
}
