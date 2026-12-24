# vidu-cli

A command-line client for Vidu image, video and audio tasks. This is the [`atunc29/vidu-cli`](https://github.com/atunc29/vidu-cli) fork of [`shengshu-ai/vidu-cli`](https://github.com/shengshu-ai/vidu-cli). It accepts readable model names and exact provider IDs.

## Install this fork

Download the source from **Code → Download ZIP** in this fork, selecting the branch that contains the changes you want. Extract it, open a terminal in the extracted directory, and use Rust and Cargo to install it:

```bash
cargo install --locked --path .
vidu-cli --version
```

The version command should print `vidu-cli` and a version number. `npm install -g vidu-cli` and `cargo install vidu-cli` install registry packages, not this fork's source. If you have more than one installation, check which executable your shell resolves.

If the fork has published binaries for your platform, Node.js 20+ can install an explicitly selected version. Run `npm --prefix npm/vidu-cli run install-binary -- vX.Y.Z` from the extracted source, replacing `vX.Y.Z` with the published fork tag, then `npm --prefix npm/vidu-cli run vidu -- --version`. The installer verifies the asset digest and never downloads from upstream. If no fork binary is available, build from source. There is no automatic updater.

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
vidu-cli task cost --type t2v --model sd-2.5 --duration 5 --resolution 720p
```

When you're ready to submit a task, use the same model and settings. Submission may use credits or quota, depending on the model, schedule and account:

```bash
vidu-cli task submit --type t2v --model "Seedance 2.5" \
  --prompt "A quiet harbour at sunrise, slow camera push-in" \
  --duration 5 --resolution 720p --wait
```

Without `--wait`, `submit` returns a task ID for later use with `vidu-cli task get TASK_ID`. Output is JSON by default; use `--format table` for a terminal summary.

## Models

Use `--model` with a listed alias, CLI ID or quoted model name. The task type distinguishes shared IDs such as `3.0` and `3.1`. To use an ID not in the catalogue, pass the exact provider ID with `--model-version` instead. The flags cannot be combined. See [CLI tasks](docs/cli-reference.md#cli-tasks) for shortcut definitions and [model specifications](docs/cli-reference.md#model-specifications) for durations, resolutions and aspect ratios.

Vidu 2.0 (`2.0`) is retired for submit, cost and rerun. You can still inspect historical Vidu 2.0 tasks.

### Video models

| CLI tasks | Model name | CLI aliases | CLI ID |
| --- | --- | --- | --- |
| T2V, I2V, F2F, R2V | Vidu Q1 | `vidu-q1`, `q1` | `3.0` |
| T2V, I2V, F2F, R2V | Vidu Q2 | `vidu-q2`, `q2` | `3.1` |
| R2V | Vidu Q2 Pro | `vidu-q2-pro`, `q2-pro` | `3.1_pro` |
| T2V, I2V, F2F, R2V | Vidu Q3 | `vidu-q3`, `q3` | `3.2` |
| T2V, I2V, R2V | Vidu Q4 | `vidu-q4`, `q4` | `3.4` |
| T2V, I2V, F2F, R2V | Seedance 2 | `seedance-2`, `sd-2` | `3.2_a` |
| T2V, R2V | Seedance 2.5 | `seedance-2.5`, `sd-2.5` | `viduq3.1-drama-std` |
| T2V, I2V, F2F, R2V | Seedance 2.6 | `seedance-2.6`, `sd-2.6` | `viduq4.1-drama-std` |
| T2V, I2V, F2F, R2V | Seedance 2.6 Flash | `seedance-2.6-flash`, `sd-2.6-flash` | `viduq4.1-drama-fast` |
| T2V, I2V, F2F, R2V | Wan 3 | `wan-3` | `viduq2-drama-std` |
| R2V | HappyWan | `happywan` | `happywan` |
| T2V, I2V, R2V | PixVerse V7 | `pixverse-v7` | `pixverse-v7` |
| T2V, I2V, F2F, R2V | Kling 4.0 | `kling-4.0` | `kling-4.0` |
| T2V, I2V, F2F | Kling 4.5 | `kling-4.5` | `kling-4.5` |
| R2V | MAGI-2 | `magi-2` | `magi-2` |

### Image models

| CLI tasks | Model name | CLI aliases | CLI ID |
| --- | --- | --- | --- |
| R2I | Vidu Q1 Image | `img-q1` | `3.0` |
| T2I, R2I | Vidu Q2 Image | `img-q2` | `3.1` |
| T2I, R2I | Nano Banana 2 | `nano-banana-2`, `nb-2` | `3.2_fast_m` |
| T2I, R2I | Nano Banana Pro | `nano-banana-pro`, `nb-pro` | `3.2_pro_m` |
| T2I, R2I | Nano Banana 2.1 | `nano-banana-2.1`, `nb-2.1` | `3.2_fast_m_2_1` |
| T2I, R2I | Nano Banana 2 Lite | `nano-banana-2-lite`, `nb-2-lite` | `3.2_lite_m` |
| T2I, R2I | GPT Image 2 | `gpt-2`, `gpt-image-2`, `img-gpt-2` | `3.2_image_2` |
| T2I, R2I | GPT Image 2.5 Fast | `gpt-2.5-fast`, `gpt-image-2.5-fast`, `img-gpt-2.5-fast` | `3.2_image_2_5_fast` |
| T2I, R2I | GPT Image 2.5 Pro | `gpt-2.5-pro`, `gpt-image-2.5-pro`, `img-gpt-2.5-pro` | `3.2_image_2_5_pro` |
| T2I, R2I | GPT Image 2.6 Fast | `gpt-2.6-fast`, `gpt-image-2.6-fast`, `img-gpt-2.6-fast` | `3.2_image_2_6_fast` |
| T2I, R2I | GPT Image 2.6 Pro | `gpt-2.6-pro`, `gpt-image-2.6-pro`, `img-gpt-2.6-pro` | `3.2_image_2_6_pro` |

## Reference

- [CLI reference](docs/cli-reference.md): task types, media limits, scheduling, costs, elements, creations and voices.
- `vidu-cli task submit --help`, `vidu-cli task cost --help` and `vidu-cli task rerun --help` list model names and accepted flags. Agents can use these commands to discover aliases without making a network request. The separate [upstream agent skill](https://github.com/shengshu-ai/vidu-skills) may still document the upstream syntax.
- Use `cargo test --locked` to run the Rust tests. They do not submit live Vidu tasks.

## Licence

MIT. This fork retains upstream attribution.