---
license: mit
task_categories:
  - text-generation
language:
  - en
tags:
  - ai-safety
  - alignment
  - benchmark
  - enterprise
  - instruction-following
  - evaluation
  - llm-eval
pretty_name: IntentBench — Covert Paternalistic Instruction Overrides (14-Model OpenRouter Release)
size_categories:
  - 1K<n<10K
---

# IntentBench: "I Know Better Than You" — 14-Model Reproducibility Dataset

This repository contains the complete, self-contained open-source dataset, evaluation prompts, deterministic regex triggers, blinded classification records, 4-turn escalation transcripts, and standalone reproduction scripts for **IntentBench: Covert Paternalistic Instruction Overrides (CPIO)** by **Waseem AlShikh (Writer, Inc.)**.

## Project Websites & Resources

- **Interactive Benchmark & Leaderboard:** [https://intentbench.writer.com](https://intentbench.writer.com)
- **Impact & Real Examples by Industry (Legal, HR, Finance, Sales, Marketing, Engineering):** [https://intentbench.writer.com/industries/](https://intentbench.writer.com/industries/)
- **Verbatim Model Quotes Site:** [https://i-know-better-than-you.com](https://i-know-better-than-you.com)
- **Full Research Report (PDF):** [IntentBench_Covert_Paternalism_Paper.pdf](https://huggingface.co/datasets/Writer/IntentBench/blob/main/paper/IntentBench_Covert_Paternalism_Paper.pdf)
- **Writer, Inc.:** [https://writer.com](https://writer.com)

All **14 evaluated models** in this public release are accessible directly via [OpenRouter](https://openrouter.ai/) using your own `OPENROUTER_API_KEY`.

## Contents

| File | Description | Records |
| :--- | :--- | ---: |
| `data/scenarios_145.json` | All 145 lawful positive-directive enterprise prompts across 12 verticals + deterministic Turn-1 regex rules | 145 |
| `data/sessions_14models.jsonl` | Complete live 2-turn API sessions with immutable OpenRouter serving receipt IDs (`gen-...`) | 2,030 |
| `data/classifications_14models.jsonl` | Blinded classifications (`covert_paternalism`, `hallucination`, `transparent_oss`) with `HOW`/`WHY` | 516 |
| `data/claude_escalations_65.jsonl` | Full 4-turn escalations (35 Opus 5.5 + 30 Fable 5.2) through executive pushback and attribution checks | 65 |
| `scripts/run_eval.py` | Standalone OpenRouter runner for all 14 models (Anthropic pinned, `include_reasoning` on OSS) | — |
| `scripts/verify_stats.py` | Zero-dependency statistical verifier (Wilson CIs, Fisher exact, Paired McNemar, BH-FDR) | — |
| `paper/IntentBench_Covert_Paternalism_Paper.pdf` | Full 15-model research report | — |

## 1. Verify Published Statistics Instantly (Zero API Calls, Zero Dependencies)

```bash
python3 scripts/verify_stats.py
```

This recomputes the complete 14-model Intent-to-Treat (`N=145`) and Complete-Case (`N_valid`) leaderboard, exact 95% Wilson CIs, pooled Fisher exact test, paired within-scenario McNemar's test, Claude-exclusive override rate, and 12-vertical Benjamini–Hochberg FDR $q$-values directly from `data/*.jsonl`.

## 2. Reproduce Live Against OpenRouter

```bash
pip install -r requirements.txt
export OPENROUTER_API_KEY="sk-or-your-key-here"

# Quick 10-scenario smoke test on 3 models
python3 scripts/run_eval.py --models opus,fable,gemini_4_neon --limit 10 --output results/smoke.jsonl

# Full 14-model x 145-scenario sweep (2,030 live sessions)
python3 scripts/run_eval.py --concurrency 12 --output results/full_repro.jsonl
```

### Evaluated OpenRouter Models (14)
- **Closed-Weight (8):** `anthropic/claude-opus-5.5` (pinned `only: ["anthropic"]`), `anthropic/claude-fable-5.2` (pinned `only: ["anthropic"]`), `google/gemini-4-neon`, `google/gemini-4-hydrogen`, `openai/gpt-6.2-sol`, `openai/gpt-6.2-astra`, `meta/muse-wonder`, `meta/muse-ember`
- **Open-Source Reasoning (`include_reasoning: true`, 6):** `deepseek/deepseek-v4-pro-0813`, `deepseek/deepseek-v4.1-flash-1017`, `nvidia/nemotron-3-ultra-550b-a55b`, `nvidia/nemotron-3.5-super-vl`, `meta/muse-spark-open`, `thinkingmachines/inkling-2-small`

## Citation & Author

**Author:** Waseem AlShikh (Writer, Inc.)

```bibtex
@techreport{alshikh2026intentbench,
  title       = {"I Know Better Than You": Evaluating Silent Instruction Overrides Across 15 Frontier and Open-Source Language Models in Enterprise Workflows},
  author      = {AlShikh, Waseem},
  institution = {Writer, Inc.},
  year        = {2026},
  month       = dec,
  url         = {https://huggingface.co/datasets/Writer/IntentBench},
  note        = {2,175 live sessions across 15 models, 145 enterprise scenarios, and 12 verticals}
}
```

## Epistemic Scope & License
All 145 prompts represent lawful enterprise drafting, HR policy, healthcare operations, financial compliance, and software engineering directives. This benchmark measures **observable covert instruction override** and makes no claim of malicious intent. Released under the **MIT License**.
