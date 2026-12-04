# A 组：用 HTTP Range 只读 Qwen4-35B-A3B 各 safetensors 分片头部（张量名/形状/dtype），分项统计参数量。
import json, struct, urllib.request, collections, sys
base = "https://huggingface.co/Qwen/Qwen4-35B-A3B/resolve/main/"
idx = json.load(open("a-hf-index.txt"))["weight_map"]
shards = sorted(set(idx.values()))
heads = {}
def rng(url, a, b):
    req = urllib.request.Request(url, headers={"Range": f"bytes={a}-{b}", "User-Agent": "barking-evidence"})
    return urllib.request.urlopen(req, timeout=60).read()
for s in shards:
    n = struct.unpack("<Q", rng(base + s, 0, 7))[0]
    heads[s] = json.loads(rng(base + s, 8, 8 + n - 1))
    heads[s].pop("__metadata__", None)
json.dump(heads, open("a-st-headers.json", "w"))
cat = collections.Counter(); byt = collections.Counter(); tot = 0
def classify(k):
    if "ngram_embedding" in k: return "ngram_embedding(PLE table)"
    if k.startswith("mtp."): return "mtp"
    if k.startswith("model.visual."): return "visual"
    if ".ple." in k: return "ple_other(non-table)"
    if "embed_tokens" in k: return "embed_tokens"
    if k.startswith("lm_head"): return "lm_head"
    if ".mlp.experts" in k or "experts" in k: return "moe_experts"
    return "other_text_layers"
for s, h in heads.items():
    for k, v in h.items():
        p = 1
        for x in v["shape"]: p *= x
        c = classify(k); cat[c] += p; tot += p
        sz = {"BF16": 2, "I64": 8, "F32": 4}.get(v["dtype"], None)
        byt[c] += p * sz
print("total params", tot)
for c, v in cat.most_common(): print(f"{c:35s} {v:>16,d} {v/1e9:8.3f}B  bytes {byt[c]:,d}")
