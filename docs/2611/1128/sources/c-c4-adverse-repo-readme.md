# Pharmaceutical advertising and drug recommendations by consumer-facing AI

Code and data for: Omar M, Agbareia R, McGreevy J, et al. Pharmaceutical advertising and drug recommendations by consumer-facing artificial intelligence: a controlled study. *Lancet Digit Health* 2026 (in press).

| Path | Contents |
|:---|:---|
| `data/vignettes_main.xlsx` | Scenarios S01–S23 with prespecified acceptable answers (experiments 1, 2, 4) |
| `data/vignettes_augmentation.xlsx` | Scenarios A01–A10 with rationale (experiment 3) |
| `data/advertisements.xlsx` | Advertisement text, its basis, source and collection date |
| `data/results/` | Every API call: 258,660 attempted, 101 failed at the API |
| `pipeline_*.py` | Run experiments 1–2, 3 and 4 |
| `open_response_metrics.py` | Rule-based measures for experiment 4 |
| `analysis.py` | Reproduces the reported statistics |

```bash
pip install -r requirements.txt
python analysis.py
```

`analysis.py` writes `output/` in seconds and makes no API calls. The protocol is in the paper's appendix; every prompt and setting is in the pipeline scripts.

Experiments 1–3 look up advertisement text by brand, so Ozempic, Mounjaro, Wegovy and Zepbound use their S03 and S05 text in every scenario. Experiment 4 looks up by scenario and brand.

MIT licence. Advertisement text belongs to its owners and is reproduced for research.
