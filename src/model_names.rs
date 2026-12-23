use crate::validators;
use clap::builder::{PossibleValue, PossibleValuesParser, StringValueParser, TypedValueParser};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Media {
    Video,
    Image,
}

struct ModelName {
    media: Media,
    id: &'static str,
    name: &'static str,
    aliases: &'static [&'static str],
}

// Keep display names, CLI aliases and help together. CLI IDs have no media
// constraint here: in particular, the API uses 3.1 for both video and image.
macro_rules! model_names {
    ($( $media:ident $id:literal => $name:literal : $($alias:literal),+; )+) => {
        const NAMES: &[ModelName] = &[$(ModelName {
            media: Media::$media,
            id: $id,
            name: $name,
            aliases: &[$($alias),+],
        }),+];

        pub const HELP: &str = concat!(
            "Model names for --model (catalogued IDs, names and aliases):\n",
            $("  ", stringify!($media), ": ", $name, " [", $id, "] —", $(" ", $alias,)+ "\n",)+
            "Quote names containing spaces, for example --model \"Seedance 2.5\"."
        );
    };
}

model_names! {
    Video "3.2_a" => "Seedance 2": "seedance-2", "sd-2";
    Video "viduq3.1-drama-std" => "Seedance 2.5": "seedance-2.5", "sd-2.5";
    Video "viduq2-drama-std" => "Wan 3": "wan-3";
    Video "3.0" => "Vidu Q1": "vidu-q1", "q1";
    Video "3.1" => "Vidu Q2": "vidu-q2", "q2";
    Video "3.1_pro" => "Vidu Q2 Pro": "vidu-q2-pro", "q2-pro";
    Video "3.2" => "Vidu Q3": "vidu-q3", "q3";
    Video "3.4" => "Vidu Q4": "vidu-q4", "q4";
    Video "happywan" => "HappyWan": "happywan";
    Video "pixverse-v7" => "PixVerse V7": "pixverse-v7";
    Video "kling-4.0" => "Kling 4.0": "kling-4.0";
    Video "magi-2" => "MAGI-2": "magi-2";
    Video "viduq4.1-drama-std" => "Seedance 2.6": "seedance-2.6", "sd-2.6";
    Video "viduq4.1-drama-fast" => "Seedance 2.6 Flash": "seedance-2.6-flash", "sd-2.6-flash";
    Video "kling-4.5" => "Kling 4.5": "kling-4.5";
    Image "3.2_lite_m" => "Nano Banana 2 Lite": "nano-banana-2-lite", "nb-2-lite";
    Image "3.0" => "Vidu Q1 Image": "img-q1";
    Image "3.1" => "Vidu Q2 Image": "img-q2";
    Image "3.2_fast_m" => "Nano Banana 2": "nano-banana-2", "nb-2";
    Image "3.2_pro_m" => "Nano Banana Pro": "nano-banana-pro", "nb-pro";
    Image "3.2_fast_m_2_1" => "Nano Banana 2.1": "nano-banana-2.1", "nb-2.1";
    Image "3.2_image_2" => "GPT Image 2": "gpt-2", "gpt-image-2", "img-gpt-2";
    Image "3.2_image_2_5_fast" => "GPT Image 2.5 Fast": "gpt-2.5-fast", "gpt-image-2.5-fast", "img-gpt-2.5-fast";
    Image "3.2_image_2_5_pro" => "GPT Image 2.5 Pro": "gpt-2.5-pro", "gpt-image-2.5-pro", "img-gpt-2.5-pro";
    Image "3.2_image_2_6_fast" => "GPT Image 2.6 Fast": "gpt-2.6-fast", "gpt-image-2.6-fast", "img-gpt-2.6-fast";
    Image "3.2_image_2_6_pro" => "GPT Image 2.6 Pro": "gpt-2.6-pro", "gpt-image-2.6-pro", "img-gpt-2.6-pro";
}

// Accept previous spellings without showing the outdated names in help.
fn compatibility_aliases(id: &str) -> &'static [&'static str] {
    match id {
        "3.2_fast_m" => &["Vidu Q3 Fast"],
        "3.2_pro_m" => &["Vidu Q3 Pro"],
        "viduq4.1-drama-std" => &["Vidu Q4.1 Drama", "q4.1-drama", "vidu-q4.1-drama"],
        _ => &[],
    }
}

#[derive(Clone, Debug)]
pub enum ModelSelection {
    Catalogued(String),
    ProviderId(String),
}

impl ModelSelection {
    pub fn id_for(&self, task_type: &str) -> Result<&str, String> {
        let input = match self {
            Self::ProviderId(id) => {
                return validators::validate_model_version(id).map(|()| id.as_str())
            }
            Self::Catalogued(input) => input.as_str(),
        };
        if let Some(&id) = validators::MODEL_VERSIONS.iter().find(|&&id| id == input) {
            return Ok(id);
        }
        let model = NAMES
            .iter()
            .find(|model| {
                model.name.eq_ignore_ascii_case(input)
                    || model
                        .aliases
                        .iter()
                        .chain(compatibility_aliases(model.id))
                        .any(|alias| alias.eq_ignore_ascii_case(input))
            })
            .ok_or_else(|| format!("Unknown model '{input}'"))?;
        let is_image = matches!(task_type, "text2image" | "reference2image");
        if is_image != (model.media == Media::Image) {
            let media = if is_image { "image" } else { "video" };
            return Err(format!(
                "Model '{input}' does not match {media} task type '{task_type}'"
            ));
        }
        Ok(model.id)
    }
}

pub fn parser() -> impl TypedValueParser<Value = ModelSelection> {
    let legacy_ids = validators::MODEL_VERSIONS
        .iter()
        .copied()
        .map(PossibleValue::new);
    let names = NAMES.iter().map(|model| {
        let mut aliases = model
            .aliases
            .iter()
            .copied()
            .filter(|alias| !validators::MODEL_VERSIONS.contains(alias));
        let preferred = aliases.next().unwrap_or(model.name);
        PossibleValue::new(preferred)
            .alias(model.name)
            .aliases(aliases.chain(compatibility_aliases(model.id).iter().copied()))
    });
    PossibleValuesParser::new(legacy_ids.chain(names)).map(ModelSelection::Catalogued)
}

pub fn raw_parser() -> impl TypedValueParser<Value = ModelSelection> {
    StringValueParser::new().try_map(|id: String| {
        validators::validate_model_version(&id)?;
        Ok::<_, String>(ModelSelection::ProviderId(id))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Group, TaskAction};
    use clap::Parser;

    #[test]
    fn full_names_and_all_aliases_resolve_on_each_command() {
        for model in NAMES {
            assert!(validators::MODEL_VERSIONS.contains(&model.id));
            let (task, wrong_task) = match model.media {
                Media::Video => ("character2video", "text2image"),
                Media::Image => ("text2image", "character2video"),
            };
            for name in std::iter::once(model.name).chain(model.aliases.iter().copied()) {
                for command in ["submit", "cost", "rerun"] {
                    let mut args = vec!["vidu-cli", "task", command, "--model", name];
                    if command == "rerun" {
                        args.push("task_old");
                    } else {
                        args.extend(["--type", task]);
                    }
                    let cli = Cli::try_parse_from(args).unwrap();
                    let Some(Group::Task { action }) = cli.group else {
                        unreachable!()
                    };
                    let selected = match *action {
                        TaskAction::Submit {
                            model_version: Some(model),
                            ..
                        }
                        | TaskAction::Cost {
                            model_version: Some(model),
                            ..
                        } => model,
                        TaskAction::Rerun {
                            model: Some(model), ..
                        } => model,
                        _ => unreachable!(),
                    };
                    assert_eq!(selected.id_for(task).unwrap(), model.id, "{name}");
                    if !validators::MODEL_VERSIONS.contains(&name) {
                        assert!(selected.id_for(wrong_task).is_err(), "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn readme_lists_each_model_and_alias_with_its_cli_id() {
        let reference = include_str!("../README.md");
        for model in NAMES {
            let modes: &[(&str, &str)] = match model.media {
                Media::Video => &[
                    ("T2V", "text2video"),
                    ("I2V", "img2video"),
                    ("F2F", "headtailimg2video"),
                    ("R2V", "character2video"),
                ],
                Media::Image => &[("T2I", "text2image"), ("R2I", "reference2image")],
            };
            let tasks = modes
                .iter()
                .filter(|(_, task)| validators::supports_generation_task(model.id, task))
                .map(|(label, _)| *label)
                .collect::<Vec<_>>()
                .join(", ");
            let aliases = model
                .aliases
                .iter()
                .map(|alias| format!("`{alias}`"))
                .collect::<Vec<_>>()
                .join(", ");
            let row = format!(
                "| {tasks} | {} | {} | `{}` |",
                model.name, aliases, model.id
            );
            assert_eq!(
                reference.lines().filter(|line| *line == row).count(),
                1,
                "{row}"
            );
        }
    }

    #[test]
    fn compatibility_names_remain_accepted() {
        for (name, id, task) in [
            ("Vidu Q3 Fast", "3.2_fast_m", "reference2image"),
            ("Vidu Q3 Pro", "3.2_pro_m", "reference2image"),
            ("Vidu Q4.1 Drama", "viduq4.1-drama-std", "character2video"),
            ("q4.1-drama", "viduq4.1-drama-std", "character2video"),
        ] {
            let cli =
                Cli::try_parse_from(["vidu-cli", "task", "cost", "--type", task, "--model", name])
                    .unwrap();
            let Some(Group::Task { action }) = cli.group else {
                unreachable!()
            };
            let TaskAction::Cost {
                model_version: Some(model_version),
                ..
            } = *action
            else {
                unreachable!()
            };
            assert_eq!(model_version.id_for(task).unwrap(), id);
        }
    }

    #[test]
    fn removed_aliases_are_rejected() {
        let image_aliases = [
            "img-gpt-2.5-f",
            "img-gpt-2.5-p",
            "img-gpt-2.6-f",
            "img-gpt-2.6-p",
            "img-q3-f",
            "img-q3-p",
            "vidu-img-q1",
            "vidu-img-q2",
            "vidu-image-q3-fast",
            "vidu-image-q3-pro",
            "img-q3-fast",
            "img-q3-pro",
        ];
        let removed_aliases = image_aliases
            .into_iter()
            .map(|alias| (alias, "text2image"))
            .chain(
                [
                    "q2-p",
                    "Seedance 2.0",
                    "Wan 3.0",
                    "pixverse",
                    "hw",
                    "wan-3.0",
                    "kling-4",
                    "2.0",
                    "vidu-2.0",
                    "Vidu 2.0",
                    "future-model_v1.2",
                ]
                .map(|alias| (alias, "character2video")),
            );
        for (alias, task_type) in removed_aliases {
            let error = Cli::try_parse_from([
                "vidu-cli", "task", "cost", "--type", task_type, "--model", alias,
            ]);
            assert!(
                matches!(error, Err(err) if err.kind() == clap::error::ErrorKind::InvalidValue)
            );
        }
    }

    #[test]
    fn cli_ids_keep_their_existing_validation_path() {
        for id in validators::MODEL_VERSIONS {
            let value = ModelSelection::Catalogued((*id).into());
            assert_eq!(value.id_for("text2video").unwrap(), *id);
            assert_eq!(value.id_for("text2image").unwrap(), *id);
        }
    }

    #[test]
    fn raw_provider_ids_are_never_translated() {
        let cmd = clap::Command::new("test");
        let parser = raw_parser();
        for id in ["3.4", "q4", "Future-model_v1.2"] {
            let value = parser.parse_ref(&cmd, None, id.as_ref()).unwrap();
            assert_eq!(value.id_for("text2video").unwrap(), id);
        }
        for id in ["2.0", "vidu-2.0", "Vidu 2.0", " q4", "", "bad/id"] {
            assert!(parser.parse_ref(&cmd, None, id.as_ref()).is_err(), "{id:?}");
        }
    }

    #[test]
    fn model_flags_are_mutually_exclusive_on_generation_commands() {
        for command in ["submit", "cost", "rerun"] {
            let mut args = vec!["vidu-cli", "task", command, "--model", "q4"];
            if command == "rerun" {
                args.push("task_old");
            } else {
                args.extend(["--type", "t2v"]);
            }
            args.extend(["--model-version", "3.4"]);
            let result = Cli::try_parse_from(&args);
            assert!(
                matches!(result, Err(err) if err.kind() == clap::error::ErrorKind::ArgumentConflict)
            );
            args[4] = "2.0";
            args[3] = "--model-version";
            args.truncate(args.len() - 2);
            assert!(
                matches!(Cli::try_parse_from(&args), Err(err) if err.to_string().contains("retired"))
            );
        }
    }
}
