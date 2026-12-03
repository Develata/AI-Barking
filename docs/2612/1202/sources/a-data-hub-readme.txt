---
title: Motubrain Open Embodied Data
emoji: 🤖
colorFrom: blue
colorTo: gray
sdk: static
app_file: index.html
pinned: false
license: other
license_name: apache-2.0-code-and-cc-by-nc-sa-4.0-data
license_link: README.md
---

# Motubrain · 具身数据开放计划 / Open Embodied Data

Published by GensPI Technology. This is the first open release in a 1,000-hour open-data plan.

Datasets: https://huggingface.co/datasets/GensPI/Motubrain-Astribot-S1 and https://modelscope.cn/datasets/GensPI/Motubrain-Astribot-S1

Models: https://huggingface.co/GensPI

Model code: https://github.com/shengshu-ai/Motubrain-2.0/

A fully static build of the open data site: four pages served from this directory with no
backend, account or websocket. Every figure, document, sample and download is a file here.

Dataset statistics come from the open corpus snapshot in `open-data/overview.json`: 36,688
interaction episodes, 288.02 hours of video and 179 task topics. MBDF and LeRobot v3 are the same
batch of data and are counted once; duration is accumulated per episode as frames / FPS, with
multiple cameras not counted twice, and topics are merged only where the task names are
identical after collection and robot prefixes are removed. These numbers describe the corpus as
it was measured — not a completed quality acceptance — and the verified, deduplicated effective
scale has not been validated.

## Licensing

Two licenses apply to different parts of this upload; neither supersedes the other.

| Part | License |
| --- | --- |
| Site code and the open-source quality-inspection operators | Apache License 2.0 — see `open-source/APACHE-2.0.txt` and `LICENSE` in the source repository |
| Dataset, corpus snapshot, videos and posters under `open-data/` | CC BY-NC-SA 4.0 (Attribution–NonCommercial–ShareAlike) |

Third-party component notices: `open-source/THIRD_PARTY_NOTICES.txt`.

Build and export instructions: `docs/static-site-deployment.md` in the source repository.
