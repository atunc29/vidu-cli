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

## Model names and aliases

`task submit`, `task cost` and `task rerun` accept the names and aliases below on either `--model` or `--model-version`. Quote values that contain spaces. Existing IDs still work; `3.1` is shared by Vidu Q2 video and Vidu Q2 Image, whereas `q2` and `img-q2` select distinct task families. The CLI forwards the same backend ID, so aliases do not change model eligibility, pricing or supported task types.

| Media | Model name | CLI Names | Legacy ID |
| --- | --- | --- | --- |
| Video | Seedance 2 | `seedance-2`, `sd-2`, `Seedance 2.0` | `3.2_a` |
| Video | Seedance 2.5 | `seedance-2.5`, `sd-2.5` | `viduq3.1-drama-std` |
| Video | Wan 3 | `wan-3.0`, `wan-3`, `Wan 3.0` | `viduq2-drama-std` |
| Video | Vidu Q1 | `vidu-q1`, `q1` | `3.0` |
| Video | Vidu Q2 | `vidu-q2`, `q2` | `3.1` |
| Video | Vidu Q2 Pro | `vidu-q2-pro`, `q2-pro`, `q2-p` | `3.1_pro` |
| Video | Vidu Q3 | `vidu-q3`, `q3` | `3.2` |
| Video | Vidu Q4 | `vidu-q4`, `q4` | `3.4` |
| Video | HappyWan | `happywan`, `hw` | `happywan` |
| Image | Vidu Q2 Image | `vidu-img-q2`, `img-q2` | `3.1` |
| Image | Vidu Q3 Fast | `vidu-image-q3-fast`, `img-q3-fast`, `img-q3-f` | `3.2_fast_m` |
| Image | Vidu Q3 Pro | `vidu-image-q3-pro`, `img-q3-pro`, `img-q3-p` | `3.2_pro_m` |
| Image | GPT Image 2 | `gpt-2`, `gpt-image-2`, `img-gpt-2` | `3.2_image_2` |
| Image | GPT Image 2.5 Fast | `gpt-2.5-fast`, `gpt-image-2.5-fast`, `img-gpt-2.5-fast` | `3.2_image_2_5_fast` |
| Image | GPT Image 2.5 Pro | `gpt-2.5-pro`, `gpt-image-2.5-pro`, `img-gpt-2.5-pro` | `3.2_image_2_5_pro` |
| Image | GPT Image 2.6 Fast | `gpt-2.6-fast`, `gpt-image-2.6-fast`, `img-gpt-2.6-fast` | `3.2_image_2_6_fast` |
| Image | GPT Image 2.6 Pro | `gpt-2.6-pro`, `gpt-image-2.6-pro`, `img-gpt-2.6-pro` | `3.2_image_2_6_pro` |

## Reference

- [CLI reference](docs/cli-reference.md): task types, media limits, scheduling, costs, elements, creations and voices.
- `vidu-cli task submit --help`, `vidu-cli task cost --help` and `vidu-cli task rerun --help` list model names and accepted flags. Agents can use these commands to discover aliases without making a network request. The separate [upstream agent skill](https://github.com/shengshu-ai/vidu-skills) may still document the upstream syntax.
- Use `cargo test --locked` to run the Rust tests. They do not submit live Vidu tasks.

## Licence

MIT. This fork retains upstream attribution.
