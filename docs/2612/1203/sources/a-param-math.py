# A 组：基于 a-st-headers.json（各分片头部的张量形状）核对官方参数口径。只读本地文件。
import json
h = json.load(open("a-st-headers.json"))
P = {}
for s, d in h.items():
    for k, v in d.items():
        p = 1
        for x in v["shape"]: p *= x
        P[k] = (p, v["dtype"])
def S(f): return sum(p for k, (p, _) in P.items() if f(k))
tot = S(lambda k: True)
ngram = S(lambda k: "ngram_embedding" in k)
mtp = S(lambda k: k.startswith("mtp."))
vis = S(lambda k: k.startswith("model.visual."))
emb = S(lambda k: k == "model.language_model.embed_tokens.weight")
head = S(lambda k: k == "lm_head.weight")
routed = S(lambda k: k.startswith("model.language_model.") and ".mlp.experts." in k)
text_rest = tot - ngram - mtp - vis - emb - head - routed
g = 1e9
print(f"total params (tensors)             {tot:>16,d} = {tot/g:.3f}B   (HF API safetensors.total = 56,823,261,843)")
print(f"n-gram/PLE embedding table         {ngram:>16,d} = {ngram/g:.3f}B")
print(f"MTP layer (own tensors)            {mtp:>16,d} = {mtp/g:.3f}B")
print(f"vision tower (ViT+merger)          {vis:>16,d} = {vis/g:.3f}B")
print(f"embed_tokens                       {emb:>16,d} = {emb/g:.3f}B")
print(f"lm_head                            {head:>16,d} = {head/g:.3f}B")
print(f"routed experts (text, 40 layers)   {routed:>16,d} = {routed/g:.3f}B")
print(f"other text params (attn/shared expert/router/hc/ple proj/norms) {text_rest:>14,d} = {text_rest/g:.3f}B")
core = routed + text_rest + emb + head
print(f"text backbone = routed+other+embed+lm_head = {core/g:.3f}B  (compare card '35B')")
print(f"backbone + vision                  = {(core+vis)/g:.3f}B")
print(f"MTP + shared embed + lm_head       = {(mtp+emb+head)/g:.3f}B (compare card '2B MTP'; inference: MTP shares embed/lm_head per config mtp_use_dedicated_embeddings=false)")
print(f"card sum 35+20+2                   = 57B ; tensor total {tot/g:.2f}B ; HF blog '~56B total'")
act_no_head = text_rest + routed * 8 / 256
print(f"active/token: other + 8/256*routed = {act_no_head/g:.3f}B ; +lm_head {(act_no_head+head)/g:.3f}B ; +embed_tokens full table {(act_no_head+head+emb)/g:.3f}B (compare blog '~3.8B', card '3B')")
bf16_bytes = sum(p * (2 if d == "BF16" else 8) for p, d in P.values())
print(f"bytes of tensors (BF16 2B, I64 8B) {bf16_bytes:,d} = {bf16_bytes/1e9:.2f} GB = {bf16_bytes/2**30:.2f} GiB")
