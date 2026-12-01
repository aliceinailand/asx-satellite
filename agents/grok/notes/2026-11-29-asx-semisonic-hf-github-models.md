# Semisonic model sourcing — HuggingFace + GitHub (lock)

**Date:** 2026-11-29  
**Alice:** Yes, **both** — HF for base/quant weights; GitHub for ASX finetunes + serving code.

## Roles
| Source | Use |
|---|---|
| **HuggingFace** | Base / quant GGUFs; easiest pull into Ollama (`ollama run hf.co/…`) or `transformers` / `huggingface_hub` download |
| **GitHub** | Custom finetune artifacts (`smollm2-135m-asx-finetune/`), Uvicorn bridge/reason app, Modelfile + deploy scripts — `git clone` → `ollama create` |

Cannot point Ollama at a raw GitHub URL the way `hf.co/` works; clone then create.

## 512 MB budget
| Quant | Runtime RAM | Fit |
|---|---|---|
| Q2_K | ~90 MB | Comfortable |
| **Q4_K_M** | ~150 MB | **Sweet spot** for headroom with Python |
| Q8_0 | ~250 MB | Tight (current `asx-smol-router-v3:q8`) |
| FP16 | ~400 MB | Too tight with Ollama + Python |

Router stays classify/route only (not prose voice). Deterministic FactSheet (`asx-fact` / `/agent/reason`) does not need a second model. Prose escalation later = optional; prefer Q4 if a second resident model is required.

## Prefer for Semisonic deploy
1. Keep **one** resident router (Q4 preferred for headroom; Q8 OK if already loaded and measured).
2. Ship reason API from GitHub (bridge + `asx_reason.py`); FactSheet rules stay deterministic.
3. HF only when pulling/updating base GGUF; ASX-specific weights live in Alice’s GitHub / local research tree.

## Non-goals
- Loading FP16 Instruct on the 512 MB box alongside Uvicorn.
- Replacing deterministic `/agent/reason` with free-form HF generation.
