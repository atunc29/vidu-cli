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

Use `--model` with a short alias such as `sd-2.6-flash`, `kling-4.5` or `nb-2-lite`. The [model catalogue](docs/cli-reference.md#models-and-task-types) lists aliases, CLI IDs and supported task types in one place. Run `vidu-cli task cost --help` to see the accepted flags.

## Reference

- [CLI reference](docs/cli-reference.md): task types, media limits, scheduling, costs, elements, creations and voices.
- `vidu-cli task submit --help`, `vidu-cli task cost --help` and `vidu-cli task rerun --help` list model names and accepted flags. Agents can use these commands to discover aliases without making a network request. The separate [upstream agent skill](https://github.com/shengshu-ai/vidu-skills) may still document the upstream syntax.
- Use `cargo test --locked` to run the Rust tests. They do not submit live Vidu tasks.

## Licence

MIT. This fork retains upstream attribution.
