#!/usr/bin/env python3
"""A6: verify constant-weight code claims for A(32,12,15).
Inputs (all local archives from sources/):
  seed  = a-brouwer-seed.bin                   (Brouwer a32.12.15.630H, 630 words, hex, length 32)
  patch = remove/add lists transcribed from echo.ls/dots-cwc (a-dots-blog.txt)
  633H  = a-brouwer-seed-a32.12.15.633H.bin    (Brouwer's file for 633, archived 2026-12-05)
  640H  = a-brouwer-seed-a32.12.15.640H.bin    (Brouwer's file for 640)
Checks: length 32, weight 15, pairwise Hamming distance >= 12, all words distinct.
Usage: python3 -I a-cwc-check.py   (run from sources/); stdlib only."""
import itertools, sys

def load(p):
    ws = []
    for ln in open(p):
        ln = ln.strip()
        if not ln or ln.startswith('$'): continue
        ws.append(int(ln, 16))
    return ws

def check(name, ws, n=32, w=15, d=12):
    print(f"[{name}] words={len(ws)} distinct={len(set(ws))}")
    bad_len = [x for x in ws if x >> n]
    bad_w = [x for x in ws if bin(x).count('1') != w]
    pairs = len(ws) * (len(ws) - 1) // 2
    mind, viol = n + 1, 0
    for i in range(len(ws)):
        a = ws[i]
        for j in range(i + 1, len(ws)):
            dist = bin(a ^ ws[j]).count('1')
            if dist < mind: mind = dist
            if dist < d: viol += 1
    ok = (not bad_len and not bad_w and len(set(ws)) == len(ws) and viol == 0)
    print(f"  words exceeding {n} bits: {len(bad_len)}; weight != {w}: {len(bad_w)}")
    print(f"  pairs checked: {pairs}; min Hamming distance: {mind}; pairs with distance < {d}: {viol}")
    print(f"  RESULT: {'PASS' if ok else 'FAIL'}  (A({n},{d},{w}) >= {len(ws)} witnessed)" if ok else "  RESULT: FAIL")
    return ok

REMOVE = "A8333726 FC23D114 C98F1CB0 8159AF86 9239C395 174781F2".split()
ADD = "EA8F1198 CB86A4B4 7A20D197 5258A799 DE6BC404 2AB73360 1361A9DC AB52A706 0351CFB2".split()
seed = load('a-brouwer-seed.bin')
print(f"seed words: {len(seed)}; remove list {len(REMOVE)}; add list {len(ADD)}")
rm = [int(x, 16) for x in REMOVE]; ad = [int(x, 16) for x in ADD]
print("all removed words present in seed:", all(x in set(seed) for x in rm))
print("added words already in seed:", sum(x in set(seed) for x in ad))
patched = [x for x in seed if x not in set(rm)] + ad
check("seed 630H", seed)
ok = check("seed minus 6 plus 9 (blog patch)", patched)
for f in ("a-brouwer-seed-a32.12.15.633H.bin", "a-brouwer-seed-a32.12.15.640H.bin"):
    ws = load(f); check(f, ws)
    if f.endswith("633H.bin"):
        print("  633H file equals patched set (as sets):", set(ws) == set(patched))
        print("  633H minus patched:", len(set(ws) - set(patched)), "; patched minus 633H:", len(set(patched) - set(ws)))
    else:
        print("  words shared with patched 633 set:", len(set(ws) & set(patched)), "; shared with 630 seed:", len(set(ws) & set(seed)))
sys.exit(0 if ok else 1)
