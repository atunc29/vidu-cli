# CLI reference

[Install and configure](../README.md) · [Model names, aliases and IDs](../README.md#models)

[CLI tasks](#cli-tasks) · [Model specifications](#model-specifications) · [Examples](#examples) · [Task management](#task-management) · [Credits and scheduling](#credits-and-scheduling) · [Media, elements and voices](#media-elements-and-voices)

## CLI tasks

| Shortcut | Full task name | Inputs and output |
| --- | --- | --- |
| `t2v` | `text2video` | Text prompt to video |
| `i2v` | `img2video` | One starting image to video |
| `f2f` | `headtailimg2video` | First and last frames to video, in order |
| `r2v` | `character2video` | Prompt and model-supported references to video |
| `t2i` | `text2image` | Text prompt to image |
| `r2i` | `reference2image` | Image references or supported materials to image |

The full names still work. `img2image` is also accepted for `r2i`.

Use `--model` with a catalogued alias, ID or quoted model name. Check [task compatibility](../README.md#models) before choosing settings.

Use `--model-version` **instead of** `--model` to pass an exact, case-sensitive provider ID. Start the ID with a letter or digit and use only ASCII letters, digits, dots, underscores or hyphens. The CLI does not expand aliases or retry with a different model. Known IDs keep their model-specific checks; for an unlisted ID, the CLI checks the task, request and billing options, and the service determines supported settings, eligibility and pricing. Unlisted IDs default to `normal` scheduling.

Vidu 2.0 (`2.0`) is retired for submit, cost and rerun. This does not affect historical reads.

## Model specifications

### Video

| Model | Duration | Resolution | Output ratio |
| --- | --- | --- | --- |
| Vidu Q1 | 5s | `1080p` | `16:9`, `9:16`, `1:1` |
| Vidu Q2 | 2–8s | `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Vidu Q2 Pro | 2–8s or `-1` | `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Vidu Q3 | 1–16s<br>R2V with `pro_ad`: 3–16s | `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Vidu Q4 | T2V: 4–15s<br>I2V: 3–16s<br>R2V: 1–16s | T2V: `720p`, `1080p`, `2k`, `4k`<br>I2V/R2V: `540p`, `720p`, `1080p`, `2k`, `4k` | T2V: `16:9`, `9:16`, `1:1`, `4:3`, `3:4`<br>I2V/R2V: `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `9:21` |
| Seedance 2 | 4–15s or `-1` | `480p`, `720p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `adaptive` |
| Seedance 2.5 | 4–30s | `480p`, `720p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Seedance 2.6 | 4–30s | `720p`, `1080p`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Seedance 2.6 Flash | 4–30s | `720p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Wan 3 | 2–30s; input video plus output ≤30s | `480p`, `720p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `adaptive` |
| HappyWan | 2–45s | `480p`, `720p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `adaptive` |
| PixVerse V7 | 3–60s | `480p`, `720p`, `1080p`, `2k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9` |
| Kling 4.0 | 3–30s | `720p`, `1080p`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `adaptive` |
| Kling 4.5 | 3–45s | `480p`, `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9`, `adaptive` |
| MAGI-2 | 4–30s | `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `21:9` |

`pro_ad` is the Q3 reference-video advertising mode (`--model q3 --type r2v --transition pro_ad`). It is a `--transition` value, not a model alias; use 3–16 seconds.

`-1` selects automatic duration where listed. For Q2/Q2 Pro above 5s and Q3/Q4 above 10s, membership may be required. Q4 `2k` and `4k` may also require membership.

**Subscription membership may be required** for Seedance, Wan, HappyWan, PixVerse, Kling, MAGI, GPT Image and Nano Banana models. The service determines eligibility and trial availability.

### Video references and first/last frames

These six models use `normal` credits and require membership. Limits below count Unicode characters and apply to reference mode unless noted. The video and audio totals are each capped at 30 seconds, separately. A dash means the input is unsupported.

| Model | Prompt limit | Images | Video clips | Audio clips | Clip length | Default |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| Seedance 2.6 | 15,000 | 30 | 10 | 10 | 4–30s | 5s, 720p |
| Seedance 2.6 Flash | 15,000 | 10 | 5 | 5 | 4–30s | 5s, 720p |
| MAGI-2 | 15,000 | 10 | 5 | — | 2–30s | 4s, 1080p |
| Kling 4.0 | 25,000 | 10 | 5 | — | 3–30s | 5s, 1080p |
| Kling 4.5 | 22,000 | First/last frames only, no R2V | — | — | — | 5s, 1080p |
| PixVerse V7 | 20,000 | 30 | 5 | 10 | 3–30s | 5s, 720p |

- Use `--type f2f --image first.jpg --image last.jpg` with either Seedance 2.6 or Kling version. Seedance follows the first frame; Kling 4.5 defaults to adaptive framing for image and frame tasks. Seedance image and frame tasks and PixVerse image tasks may omit the prompt. PixVerse image tasks default to `adaptive`.
- Both Seedance 2.6 variants and PixVerse generate audio. Seedance needs a visual reference for R2V; PixVerse accepts audio alone (WAV, MP3 or M4A). Kling 4.5 makes silent 480p drafts and 1080p clips. Only the two Seedance variants in this table allow multiple outputs (up to four).
- For a video-aware quote, upload each MP4 or MOV once and reuse the returned `ssupload_uri` with `--video`, repeated in input order. This applies to Seedance 2.6 and PixVerse R2V, and Kling 4.0 I2V, F2F and R2V. MAGI-2 prices output duration instead. The service rechecks media on submission.

```bash
# Upload sends the file to Vidu. Replace the example URI with the returned value.
vidu-cli upload ./reference.mp4
clip='ssupload:?id=123'
vidu-cli task cost --type r2v --model sd-2.6 --duration 10 --video "$clip"
# This next step spends credits.
vidu-cli task submit --type r2v --model sd-2.6 --duration 10 --video "$clip" --prompt 'Continue the shot'
```

### Image

| Model | Resolution | Output ratio |
| --- | --- | --- |
| Vidu Q1 Image | `1080p` | `16:9`, `9:16`, `1:1` |
| Vidu Q2 Image | `1080p`, `2k`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `auto`; positive ratios from `1:10` to `10:1` |
| Nano Banana 2 and Pro | `1080p`, `2k`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `auto` |
| Nano Banana 2.1 | `1080p`, `2k`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| Nano Banana 2 Lite | `1080p` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4` |
| GPT Image 2, 2.5 Fast/Pro, 2.6 Fast/Pro | `1080p`, `2k`, `4k` | `16:9`, `9:16`, `1:1`, `4:3`, `3:4`, `auto` |

Image duration is always zero. GPT Image 2.6 outputs PNG by default; `--output-format svg` takes one sample, and `--output-format gif` uses a square preset (`896x896_9` by default, or `640x640_16`).

### Common options

| Flag | When to use |
| --- | --- |
| `--enhance` | Opt into prompt enhancement for generation; off by default |
| `--prompt` / `--prompt-path` | Inline prompt or UTF-8 prompt file, up to 1 MiB for a file |
| `--image` | Repeat to supply images in order; accepts local files, supported HTTPS URLs or `ssupload:` references |
| `--video`, `--audio`, `--material` | Add supported media references; materials use `name:id:version` |
| `--with-audio=true` / `--with-audio=false` | Request or disable generated sound for video. `--audio` is an input, not an output toggle |
| `--duration`, `--resolution`, `--aspect-ratio` | Use the model tables above. For frame-based video, omit `--aspect-ratio` to use the input framing. |
| `--sample-count` | Number of outputs, default `1`; model and account limits apply |
| `--codec` | Video codec; defaults to `h265` |
| `--wait --timeout SECONDS --output PATH` | Wait for a submitted job and optionally download its output |

Seedance 2, Seedance 2.5, Wan 3, Q4 and HappyWan have model-specific input limits. For example, HappyWan takes up to 50 direct images, 10 videos and 10 audio files, with separate 45s totals for reference video and audio. For HappyWan quotes with reference video, add `--reference-video-duration-ms`. See `vidu-cli task submit --help` for the full input, flag and file rules.

## Examples

Request a quote first. These commands do not upload files, start jobs or spend credits:

```bash
vidu-cli task cost --type t2i --model nb-2.1 \
  --resolution 1080p --aspect-ratio 16:9 --schedule-mode normal

vidu-cli task cost --type t2v --model-version viduq4.1-drama-fast \
  --duration 5 --resolution 1080p --aspect-ratio 16:9 \
  --with-audio=true --schedule-mode normal
```

Submit only when you want to generate. The commands below **can spend credits**:

```bash
vidu-cli task submit --type t2i --model nb-2.1 \
  --prompt "A blue ceramic mug on a wooden table, soft morning light" \
  --resolution 1080p --aspect-ratio 16:9 --schedule-mode normal --wait

vidu-cli task submit --type t2v --model sd-2.6-flash \
  --prompt "Slow tracking shot along a harbour at dawn, gulls and gentle waves" \
  --duration 5 --resolution 1080p --aspect-ratio 16:9 \
  --with-audio=true --schedule-mode normal --wait
```

## Task management

| Command | Purpose |
| --- | --- |
| `task list --state success --pagesz 20` | Browse history; continue with `--page-token` |
| `task get "$TASK_ID" --details` | Inspect settings, state and creations |
| `task wait "$TASK_ID" --output ./results` | Wait for and download an existing result |
| `task rerun "$TASK_ID"` | Start a new job from stored inputs; can spend credits |
| `task cancel "$TASK_ID"` | Request cancellation of a task |

JSON is the default output. Use `--format table` for terminal summaries. A local timeout does not cancel a server task. Retain the task ID and use `task wait` rather than resubmitting to recover a pending result.

## Credits and scheduling

- `task cost` quotes the selected generation settings. `quota credit`, `quota pass` and `quota records` check balances and history.
- `normal` uses standard credits. `nopeak` uses off-peak quota where available. `claw_pass` requires compatible models and an eligible account. Pass `--schedule-mode normal` explicitly for Seedance 2.6/Flash, Kling 4.0/4.5, MAGI-2, PixVerse V7 and Nano Banana 2.1/Lite. Seedance 2.5, Wan 3 and HappyWan default to normal.
- Never infer consent from an off-peak acceleration quote. Choose `--nopeak-accelerated=true` only after agreeing to the price. Use `task accelerate ID...` to quote existing tasks; `--confirm` can spend credits.
- `--use-trial` is available for eligible GPT Image 2.6 requests with one 1080p sample and normal scheduling. The service determines trial availability.

## Media, elements and voices

| Command family | Use |
| --- | --- |
| `upload ./reference.jpg` | Upload an image and return a reusable reference |
| `task upscale`, `task upscale-cost`, `task upscale-image` | Upscale media or estimate video upscaling cost |
| `task compose`, `task extend` | Combine or extend clips |
| `element list`, `element get`, `element create`, `element update` | Manage reusable references |
| `creation list`, `creation favorite`, `creation unfavorite` | Browse and organise creations |
| `task tts`, `task tts-cost`, `task tts-voices` | Generate, quote or list text-to-speech voices |
| `task lip-sync`, `task lip-sync-cost`, `task lip-sync-voices` | Generate, quote or list lip-sync voices |
| `voice list`, `voice create`, `voice wait` | Manage personal cloned voices |

Run `vidu-cli <command> --help` for arguments and options. Task IDs, creation IDs, upload IDs and voice IDs are different identifiers.