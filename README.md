# vidu-cli

A command-line client for Vidu image, video and audio tasks. This is the [`atunc29/vidu-cli`](https://github.com/atunc29/vidu-cli) fork of [`shengshu-ai/vidu-cli`](https://github.com/shengshu-ai/vidu-cli). It accepts readable model names without breaking scripts that use the original IDs.

## Install this fork

Download the source from **Code → Download ZIP** in this fork, selecting the branch that contains the changes you want. Extract it, open a terminal in the extracted directory, and use Rust and Cargo to install it:

```bash
cargo install --locked --path .
vidu-cli --version
```

The version command should print `vidu-cli` and a version number. `npm install -g vidu-cli` and `cargo install vidu-cli` install registry packages, not this fork's source. If you have more than one installation, check which executable your shell resolves.

## Configure Vidu access

Set `VIDU_TOKEN` to your Vidu token in your shell or secret manager. Set `VIDU_BASE_URL` for the region your account uses:

| Variable | Purpose |
| --- | --- |
| `VIDU_TOKEN` | Required for authenticated commands. Keep it out of source, logs and chat. |
| `VIDU_BASE_URL` | Defaults to `https://service.vidu.cn`. Use `https://service.vidu.com` for the global service. |

## Quick start

Check your available credits, then request a quote. Neither command submits a generation task:

```bash
vidu-cli quota credit
vidu-cli task cost --type text2video --model sd-2.5 --duration 5 --resolution 720p
```

When you're ready to submit a task, use the same model and settings. Submission may use credits or quota, depending on the model, schedule and account:

```bash
vidu-cli task submit --type text2video --model "Seedance 2.5" \
  --prompt "A quiet harbour at sunrise, slow camera push-in" \
  --duration 5 --resolution 720p --wait
```

Without `--wait`, `submit` returns a task ID for later use with `vidu-cli task get TASK_ID`. Output is JSON by default; use `--format table` for a terminal summary.

## Models

Use `--model` with a CLI alias, a CLI ID or a quoted model name. The task type distinguishes shared IDs such as `3.0` and `3.1`. See [model specifications](docs/cli-reference.md#model-specifications) for durations, resolutions and aspect ratios.

### Video models

**T** = `text2video` · **I** = `img2video` · **F** = `headtailimg2video` · **R** = `character2video`.

| CLI tasks | Model name | CLI aliases | CLI ID |
| --- | --- | --- | --- |
| T, I, F, R | Seedance 2 | `seedance-2`, `sd-2` | `3.2_a` |
| T, R | Seedance 2.5 | `seedance-2.5`, `sd-2.5` | `viduq3.1-drama-std` |
| T, I, F, R | Wan 3 | `wan-3.0`, `wan-3` | `viduq2-drama-std` |
| T, I, F, R | Vidu Q1 | `vidu-q1`, `q1` | `3.0` |
| T, I, F, R | Vidu Q2 | `vidu-q2`, `q2` | `3.1` |
| R | Vidu Q2 Pro | `vidu-q2-pro`, `q2-pro` | `3.1_pro` |
| T, I, F, R | Vidu Q3 | `vidu-q3`, `q3` | `3.2` |
| I, R | Vidu Q4 | `vidu-q4`, `q4` | `3.4` |
| R | HappyWan | `happywan`, `hw` | `happywan` |
| T, I, R | PixVerse V7 | `pixverse-v7`, `pixverse` | `pixverse-v7` |
| T, I, R | Kling 4.0 | `kling-4.0`, `kling-4` | `kling-4.0` |
| R | MAGI-2 | `magi-2` | `magi-2` |
| T, I, R | Seedance 2.6 | `seedance-2.6`, `sd-2.6` | `viduq4.1-drama-std` |
| T, I, R | Seedance 2.6 Flash | `seedance-2.6-flash`, `sd-2.6-flash` | `viduq4.1-drama-fast` |
| T, I | Kling 4.5 | `kling-4.5` | `kling-4.5` |
| I, R | Vidu 2.0 | `vidu-2.0` | `2.0` |

### Image models

**T** = `text2image` · **R** = `reference2image`.

| CLI tasks | Model name | CLI aliases | CLI ID |
| --- | --- | --- | --- |
| T, R | Nano Banana 2 Lite | `nano-banana-2-lite`, `nb-2-lite` | `3.2_lite_m` |
| R | Vidu Q1 Image | `vidu-img-q1`, `img-q1` | `3.0` |
| T, R | Vidu Q2 Image | `vidu-img-q2`, `img-q2` | `3.1` |
| T, R | Nano Banana 2 | `nano-banana-2`, `nb-2`, `vidu-image-q3-fast`, `img-q3-fast` | `3.2_fast_m` |
| T, R | Nano Banana Pro | `nano-banana-pro`, `nb-pro`, `vidu-image-q3-pro`, `img-q3-pro` | `3.2_pro_m` |
| T, R | Nano Banana 2.1 | `nano-banana-2.1`, `nb-2.1` | `3.2_fast_m_2_1` |
| T, R | GPT Image 2 | `gpt-2`, `gpt-image-2`, `img-gpt-2` | `3.2_image_2` |
| T, R | GPT Image 2.5 Fast | `gpt-2.5-fast`, `gpt-image-2.5-fast`, `img-gpt-2.5-fast` | `3.2_image_2_5_fast` |
| T, R | GPT Image 2.5 Pro | `gpt-2.5-pro`, `gpt-image-2.5-pro`, `img-gpt-2.5-pro` | `3.2_image_2_5_pro` |
| T, R | GPT Image 2.6 Fast | `gpt-2.6-fast`, `gpt-image-2.6-fast`, `img-gpt-2.6-fast` | `3.2_image_2_6_fast` |
| T, R | GPT Image 2.6 Pro | `gpt-2.6-pro`, `gpt-image-2.6-pro`, `img-gpt-2.6-pro` | `3.2_image_2_6_pro` |

## Reference

- [CLI reference](docs/cli-reference.md): task types, media limits, scheduling, costs, elements, creations and voices.
- `vidu-cli task submit --help`, `vidu-cli task cost --help` and `vidu-cli task rerun --help` list model names and accepted flags. Agents can use these commands to discover aliases without making a network request. The separate [upstream agent skill](https://github.com/shengshu-ai/vidu-skills) may still document the upstream syntax.
- Use `cargo test --locked` to run the Rust tests. They do not submit live Vidu tasks.

## Licence

MIT. This fork retains upstream attribution.
