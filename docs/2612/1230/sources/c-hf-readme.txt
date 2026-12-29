---
license: apache-2.0
pipeline_tag: robotics
base_model: Qwen/Qwen3.5-4B
tags:
- robotics
- robot-control
- vision-language-action
- vla
- opendm
- dexinf
- safetensors
- dm1-flash
---

# DM1-Flash

![DM1-Flash: Towards Dexterous Intelligence](assets/dm1-flash-header.jpg)

<p align="center">
  <a href="https://dexmal.github.io/opendm/paper/DM1-Flash-Towards-Dexterous-Intelligence.pdf"><img src="https://img.shields.io/badge/%F0%9F%93%84-Tech_Report-b31b1b" alt="Tech Report"></a>
  <a href="https://www.dexmal.com/blog/dm1-flash"><img src="https://img.shields.io/badge/📖-Tech_Blog-blue" alt="Tech Blog"></a>
  <a href="https://github.com/dexmal/opendm"><img src="https://img.shields.io/badge/GitHub-OpenDM-181717?logo=github" alt="GitHub OpenDM"></a>
  <a href="https://www.modelscope.cn/models/Dexmal/DM1-Flash" title="DM1-Flash on ModelScope"><img src="https://img.shields.io/badge/ModelScope-DM1--Flash-624AFF" alt="DM1-Flash on ModelScope"></a>
  <a href="https://maas.dexmal.com/" title="Dexmal MaaS platform"><img src="https://img.shields.io/badge/MaaS-Online-brightgreen.svg" alt="MaaS Online"></a>
</p>

**DM1-Flash** is a lightweight 5B-parameter robot foundation model from Dexmal that unifies reasoning and dexterous manipulation in a single policy. It learns *what to do* and *how to move* from demonstrations paired with the reasoning behind each action. DM1-Flash can read text in a scene, plan and execute multistep tasks, and correct errors using visual feedback. A shared action representation enables zero-shot transfer across robot configurations. The same model supports **Thinking** for explicit reasoning and **Non-Thinking** for direct, low-latency action generation.

[Quick Start](#quick-start) | [Deploy with vLLM-Omni](#deploy-with-vllm-omni) | [Evaluation results](#model-evaluation) | [License](#license)

## Quick Start

Run the following commands in the same terminal to serve DM1-Flash with [Dexinf](https://hub.docker.com/r/dexmal/dexinf).

- **System** — Linux x86-64, Docker, NVIDIA Container Toolkit, and a CUDA 12.8-compatible driver.
- **Hardware** — Dexinf detects the GPU automatically. The image supports RTX 4090, H100 80GB HBM3, and RTX PRO 6000 Blackwell. We tested both inference modes on a single RTX 4090 (24 GB) and verified GPU detection on H100 80GB HBM3. Allow about 21 GiB of free host RAM at startup and 20.2 GiB of disk space for the model, plus space for Docker, runtime files, and caches.
- **Tools** — Python 3, curl, and the [Hugging Face CLI](https://huggingface.co/docs/huggingface_hub/guides/cli). Run `hf auth login` if prompted for access.

### 1. Download the runtime and model

```bash
docker pull dexmal/dexinf:runtime-0.1.1
hf download Dexmal/DM1-Flash --local-dir ./dm1-flash
DM1_FLASH_DIR="$(realpath ./dm1-flash)"
```

### 2. Start the server

Keep `--candidate` for this runtime version. Wait for the readiness check to succeed.

```bash
docker run --rm -d --name dexinf-dm1 --gpus 'device=0' \
  -p 127.0.0.1:8000:8000 \
  --mount type=bind,src="$DM1_FLASH_DIR",dst=/models/dm1-flash,readonly \
  dexmal/dexinf:runtime-0.1.1 serve-checkpoint --model /models/dm1-flash --candidate

curl -fsS --retry 45 --retry-all-errors --retry-delay 3 --retry-max-time 150 \
  http://127.0.0.1:8000/ready
```

<details>
<summary>GPU selection</summary>

The server selects a profile for the visible GPU at startup. To select a profile explicitly, append `--target nvidia/rtx4090`, `--target nvidia/h100`, or `--target nvidia/pro6000` after `--candidate`. The flag takes precedence over the container environment variable `DEXINF_DM1_TARGET`. The profile must match the GPU. RTX 4090 D, H100 PCIe, and H200 are unsupported.

</details>

### 3. Send an inference request

This example uses a synthetic PiperX observation. The client defaults to **Non-Thinking** mode. For **Thinking** mode, add `--mode cot` before `--instruction`.

```bash
example="$DM1_FLASH_DIR/examples/piperx"
python3 "$DM1_FLASH_DIR/infer.py" --instruction "pick up the blue block" \
  --states "$example/states.json" \
  --image "$example/head.png" \
  --image "$example/left.png" \
  --image "$example/right.png" > actions.json
```

The client sends a multipart request to `POST /v1/infer` and saves the full JSON response in `actions.json`. For this PiperX example, `actions` contains 50 steps with 14 values each. Read `metadata.latency_ms` for server latency. To use another robot, select its profile with `--robot` and check `GET /{robot}/metadata` for camera order, dimensions, and units.

<details>
<summary>Client options and input/output formats</summary>

Run `python3 "$DM1_FLASH_DIR/infer.py" --help` for the full list of options.

| Optional client setting | Default | Meaning |
| --- | --- | --- |
| `--url` | `http://127.0.0.1:8000` | Dexinf server base URL. |
| `--transport` | `multipart` | Use `json` to send Base64-encoded images. |
| `--mode` | `no_cot` | `no_cot` (Non-Thinking) generates actions directly. `cot` (Thinking) also returns `thinking` and `answer`. |
| `--control`, `--output` | `tcp` | `tcp` returns absolute TCP targets. `joint` runs inverse kinematics and returns joint commands. |
| `--robot`, `--robot-type` | `piperx` | Supported profiles are `dosw1`, `aloha`, `yam`, `nexarm`, `franka`, `so101_nexarm`, `so101`, `arx5`, and `piperx`. |
| `--state-space` | `joint` | Use `joint` for joint commands. TCP output also accepts `tcp` or `eef` feedback. |
| `--joint-units` | `lerobot_degrees` for SO101 joint input | Also accepts `urdf_radians` or `lerobot_normalized`. |
| `--calibration` | Omitted | Path to the encoder calibration JSON. Required for normalized SO101 joint input. |

The client sends `mode`, `robot_type`, `output`, and `state_space` in the request body alongside `text`, `states`, and `image_keys`. The CLI defaults above apply even if the server has different defaults. For SO101 + NexArm joint feedback, the client reads `calibration_sha256.left` from `GET /so101_nexarm/metadata`. Use `--calibration-sha256` to supply the left-arm digest directly.

**Multipart** sends `states` as JSON text and repeats the `image` field for each camera. To call the API directly with the same example files, run the following command.

```bash
curl -fsS http://127.0.0.1:8000/v1/infer \
  -F mode=no_cot -F robot_type=piperx -F output=tcp -F state_space=joint \
  -F 'text=pick up the blue block' -F "states=<$example/states.json" \
  -F "image=@$example/head.png" -F "image=@$example/left.png" -F "image=@$example/right.png"
```

**JSON** sends `states` as an array of numbers and `images` as an array of Base64 strings in camera order. The same client can encode the files for you.

```bash
python3 "$DM1_FLASH_DIR/infer.py" --transport json --robot-type piperx --output tcp \
  --instruction "pick up the blue block" --states "$example/states.json" \
  --image "$example/head.png" --image "$example/left.png" --image "$example/right.png" > actions.json
```

Both formats return `actions` and `metadata.latency_ms`. The compatibility field `response` contains the same array as `actions`.

In the example, images are ordered by camera (head, left wrist, right wrist). The input state lists six joint angles in radians and the gripper opening in metres for each arm, left arm first.

Each step in `actions` gives the left arm’s target followed by the right arm’s. Each target includes XYZ position in metres and a rotation vector in radians relative to the arm’s base, followed by the gripper opening in metres.

</details>

<details>
<summary>Compatibility with older clients</summary>

Use `POST /v1/infer` for new integrations. `POST /process_frame` is an alias with the same request and response formats.

The standalone server also accepts `POST /{mode}/{robot}/{control}/process_frame`. This example requests TCP targets for PiperX in Non-Thinking mode. Read the actions from `response` on this legacy route.

```bash
example="$DM1_FLASH_DIR/examples/piperx"
curl -fsS http://127.0.0.1:8000/no_cot/piperx/tcp/process_frame \
  -F 'text=pick up the blue block' -F state_space=joint -F "states=<$example/states.json" \
  -F "image=@$example/head.png" -F "image=@$example/left.png" -F "image=@$example/right.png"
```

</details>

**Before running on hardware**, check calibration, synchronize camera frames with the measured robot state, and validate targets in simulation or a controlled environment. The synthetic example only tests the API.

Stop the server with `docker stop --time 180 dexinf-dm1`.

## Deploy with vLLM-Omni

You can also serve DM1-Flash with [vLLM-Omni](https://github.com/vllm-project/vllm-omni) using the [`vllm/vllm-omni:dm1-flash`](https://hub.docker.com/layers/vllm/vllm-omni/dm1-flash/images/sha256-f438d5165c597f1014e5d16c71c539fa6b58b528d38556fc1ec0a5d93ee78915) Docker image. This experimental single-GPU deployment exposes an [OpenPI](https://github.com/Physical-Intelligence/openpi/tree/main/packages/openpi-client) WebSocket policy endpoint for **PiperX** dual-arm absolute TCP targets.

<details>
<summary>vLLM-Omni deployment steps</summary>

- **System** — Linux (`amd64` or `arm64`), Docker, NVIDIA Container Toolkit, and a CUDA 13.0-compatible driver.
- **Hardware** — One NVIDIA GPU (`TP=1`), serving one observation per request. The image bundles optimized Hopper (SM90, e.g. H100 / H200) CUDA kernels with policy CUDA graph capture and falls back to BF16 PyTorch execution on other GPUs.
- **Tools** — Python 3, curl, the [Hugging Face CLI](https://huggingface.co/docs/huggingface_hub/guides/cli), and `openpi-client` (with `typing-extensions`) for the client example.

### 1. Pull the image and download the model

Skip the `hf download` step if you already downloaded `./dm1-flash` above.

```bash
docker pull vllm/vllm-omni:dm1-flash
hf download Dexmal/DM1-Flash --local-dir ./dm1-flash
DM1_FLASH_DIR="$(realpath ./dm1-flash)"
```

To pin the exact `linux/amd64` image digest, pull and run `vllm/vllm-omni@sha256:f438d5165c597f1014e5d16c71c539fa6b58b528d38556fc1ec0a5d93ee78915`.

### 2. Start the vLLM-Omni server

The image entrypoint runs `vllm serve /models/dm1-flash --omni --deploy-config /opt/dm1-flash/vllm_omni/deploy/dm1_flash.yaml --host 0.0.0.0 --port 8000`, so mounting the checkpoint at `/models/dm1-flash` starts the server directly. Wait for `/health` to succeed.

```bash
docker run --rm -d --name vllm-omni-dm1 --gpus 'device=0' --shm-size 8g \
  -p 127.0.0.1:8000:8000 \
  --mount type=bind,src="$DM1_FLASH_DIR",dst=/models/dm1-flash,readonly \
  vllm/vllm-omni:dm1-flash

curl -fsS --retry 45 --retry-all-errors --retry-delay 3 --retry-max-time 150 \
  http://127.0.0.1:8000/health
```

### 3. Send an OpenPI inference request

vLLM-Omni serves robot policy inference over MessagePack WebSocket frames at `ws://127.0.0.1:8000/v1/realtime/robot/openpi`. Install the client dependencies and run the synthetic PiperX sample included in the checkpoint.

```bash
pip install openpi-client typing-extensions

python3 - "$DM1_FLASH_DIR/examples/piperx" <<'PY'
import json
import sys
from pathlib import Path

import numpy as np
from openpi_client.websocket_client_policy import WebsocketClientPolicy
from PIL import Image

sample = Path(sys.argv[1])
policy = WebsocketClientPolicy(host="ws://127.0.0.1:8000/v1/realtime/robot/openpi")
obs = {
    "images": {
        "head": np.array(Image.open(sample / "head.png").convert("RGB")),
        "left_wrist": np.array(Image.open(sample / "left.png").convert("RGB")),
        "right_wrist": np.array(Image.open(sample / "right.png").convert("RGB")),
    },
    "state": np.array(json.loads((sample / "states.json").read_text()), dtype=np.float64),
    "prompt": "pick up the blue block",
    "seed": 42,
}
actions = np.asarray(policy.infer(obs))
print(actions.shape, actions.dtype)
PY
```

The response is a `float32` array of shape `(50, 14)` containing 50 steps of absolute dual-arm TCP targets (left arm followed by right arm: XYZ position in metres, rotation vector in radians, and gripper opening in metres).

### OpenPI request fields and current scope

| Field | Contract |
| --- | --- |
| `images` | Mapping with `head`, `left_wrist`, and `right_wrist`. Each is a synchronized HWC `uint8` RGB array of shape `[480, 640, 3]`. |
| `prompt` | Task instruction text. The server builds the model prompt template automatically. |
| `state` | 14 finite numbers, left arm then right. With the default `state_space="joint"`, each arm provides six joint angles in radians followed by gripper opening in metres (`[0, 0.07]`). |
| `state_space` | Optional, defaults to `joint`. With `tcp`, supply XYZ in metres, rotation vector in radians, and gripper opening in metres in each arm's base frame. |
| `seed` | Optional integer for deterministic flow-matching noise sampling. |
| `enable_cot` | Optional boolean, defaults to `False` (**Non-Thinking**). Set `True` for **Thinking** mode (on Hopper SM90, uses INT8 quantized decoding; on other GPUs, uses the BF16 path). |

Current scope: single-GPU (`TP=1`), one observation per request, and PiperX dual-arm absolute TCP output (`50 × 14`). The OpenPI WebSocket returns only the actions array and does not include collision checking, tracking control, inverse kinematics (`joint` output), history frames, batching, or other robot profiles.

Stop the server with `docker stop vllm-omni-dm1`.

</details>

## Model Evaluation

### Real-world zero-shot manipulation

DM1-Flash completed 336 of 534 trials in Thinking mode across 178 tasks, each with three initial layouts. Time per success excludes failed trials, while the hourly rate accounts for all trials.

| Model | Success rate | Mean task completion | Time per success | Successes per hour |
| --- | ---: | ---: | ---: | ---: |
| DM1-Flash (Thinking) | 62.92% | 83.15% | 64.25 s | 24.86 |
| DM1-Flash (Non-Thinking) | 54.87% | — | — | — |
| DM0.5 | 24.16% | 39.06% | 63.29 s | — |
| Skydive | 34.27% | 57.51% | 264.71 s | 3.94 |
| GPT-6.3 Astra | 74.16% | 90.29% | 1,028.37 s | 2.26 |

### Cross-embodiment transfer

We tested one checkpoint on 78 tasks across eight robot configurations without fine-tuning. It achieved 23.08% success on an SO-101 + NexArm setup unseen during training.

<details>
<summary>Success rates by robot</summary>

| Robot | DM1-Flash success rate | DM0.5 success rate |
| --- | ---: | ---: |
| W1 | 88.46% | 53.85% |
| ALOHA | 48.72% | 21.79% |
| Franka | 69.23% | 34.62% |
| Dual ARX5 | 47.44% | 0.00% |
| Dual PiperX | 33.33% | 0.00% |
| YAM | 60.26% | 0.00% |
| SO-101 (single arm) | 38.46% | 0.00% |
| SO-101 + NexArm | 23.08% | 0.00% |

</details>

### Public robot benchmarks

We used the same checkpoint for all four benchmarks without task-specific fine-tuning. On RoboChallenge Zero, DM1-Flash averaged 166.13 seconds per trial, the fastest of the 12 models evaluated.

| Benchmark | Setting | Evaluation size | Metric | DM1-Flash | DM0.5 | π0.5 |
| --- | --- | --- | --- | ---: | ---: | ---: |
| RoboChallenge Zero | Real world | 8 tasks, 40 trials | Success rate | 35.00% | — | — |
| RoboChallenge Zero | Real world | 8 tasks, 40 trials | Progress score | 22.50 | — | — |
| LIBERO-PRO | Simulation | 10,000 trials | Success rate | 75.14% | — | 53.20% |
| RoboLab | Simulation | 120 tasks | Success rate | 61.25% | — | 28.00% |
| RoboDojo-Sim | Simulation | 42 tasks | Success rate | 35.03% | 19.34% | 6.91% |
| RoboDojo-Sim | Simulation | 42 tasks | Score | 44.41 | 24.90 | 11.41 |

The DM0.5 and π0.5 baselines on RoboDojo-Sim use fine-tuned policies ([OpenDM](https://github.com/dexmal/opendm)).

### Humanoid fine-tuning

We fine-tuned separate [LocoManiLab checkpoints](https://huggingface.co/Dexmal/DM1-Flash-LocoManiLab) for atomic and compositional tasks on a simulated Unitree G1. Policy generalization covers 234 equally weighted tasks. Domain randomization averages three levels of visual perturbation on 100 seen tasks.

| LocoManiLab success rate | DM1-Flash | DM0.5 | π0.5 |
| --- | ---: | ---: | ---: |
| Policy generalization | 50.26% | 42.70% | 36.50% |
| Domain randomization | 80.57% | 70.20% | 60.50% |

### Embodied vision-language understanding

DM1-Flash averaged 76.39 out of 100 across 13 equally weighted zero-shot benchmarks.

<details>
<summary>Scores by model and capability</summary>

| Model | Referring & affordance (5) | Spatial placement (4) | 3D reasoning (1) | General & embodied QA (3) | Mean |
| --- | ---: | ---: | ---: | ---: | ---: |
| DM1-Flash (5B) | 77.78 | 74.99 | 85.05 | 73.07 | 76.39 |
| PhysBrain 1.5 (8B) | 76.88 | 66.30 | 86.20 | 76.90 | 74.35 |
| Hy-E-VLM-1.0 (30B-A3B) | 73.56 | 63.28 | 70.00 | 79.27 | 71.44 |
| Claude Fable 5.2 (High) | 66.65 | 72.07 | 84.19 | 68.62 | 70.12 |
| GPT-6.3 Astra (High) | 82.10 | 85.98 | 94.48 | 89.97 | 86.06 |
| Gemini 4 Neon (High) | 83.92 | 90.55 | 95.90 | 82.96 | 86.66 |

</details>

## License

The [DM1-Flash weights](LICENSE) and the [Qwen3.5-4B backbone](https://huggingface.co/Qwen/Qwen3.5-4B/blob/main/LICENSE) are both licensed under Apache 2.0.

## Community and Support

- Find Dexmal research and product updates on the [Dexmal website](https://www.dexmal.com/).
- Report issues with OpenDM on [GitHub Issues](https://github.com/dexmal/opendm/issues).
- Join the WeChat discussion using the [OpenDM community QR code](https://raw.githubusercontent.com/dexmal/opendm/main/docs/image/wechat.jpeg).
