# 从 AA 排行榜页面的 RSC 载荷里抽出指定 agent 行的顶层标量与成本、token、时间字段（不解析 evals 细节）
import re, sys, json
path = sys.argv[1]
wanted = sys.argv[2:]  # displayLabel 子串，如 "Copilot Fusion (max)"
src = open(path, encoding="utf-8", errors="replace").read()
txt = src.replace('\\"', '"').replace('\\\\', '\\')
dec = json.JSONDecoder()
KEYS = ("cost", "token", "time", "duration", "index", "score", "router", "default")

def walk(o, prefix, out, depth=0):
    if depth > 4:
        return
    if isinstance(o, dict):
        for k, v in o.items():
            p = f"{prefix}.{k}" if prefix else k
            if isinstance(v, (int, float, str, bool)) or v is None:
                if any(s in k.lower() for s in KEYS):
                    out.append((p, v))
            elif isinstance(v, (dict, list)):
                walk(v, p, out, depth + 1)
    elif isinstance(o, list):
        for i, v in enumerate(o[:3]):
            walk(v, f"{prefix}[{i}]", out, depth + 1)

for m in re.finditer(r'\{"id":"[0-9a-f]+","isDefault"', txt):
    try:
        obj, _ = dec.raw_decode(txt[m.start():])
    except Exception:
        continue
    label = obj.get("displayLabel", "")
    if not any(w in label for w in wanted):
        continue
    out = []
    walk(obj, "", out)
    print("ROW:", label)
    for p, v in out:
        print("   ", p, "=", v)
