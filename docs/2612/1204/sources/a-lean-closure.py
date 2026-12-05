#!/usr/bin/env python3
"""A2: import-closure scan of OAI.* Lean modules reachable from OAI.Geometry.SmoothPoincare
at openai/math commit 231fff3d. Fetches raw files (cached), greps for sorry/admit/axiom etc.
Usage: a-lean-closure.py <cache_dir> <output.txt>"""
import sys, re, os, urllib.request, concurrent.futures as cf, time
SHA = "231fff3d84657fd4e36282e32c099d048bbe6b68"
RAW = f"https://raw.githubusercontent.com/openai/math/{SHA}/lean/"
cache, out = sys.argv[1], sys.argv[2]
def get(mod):
    rel = mod.replace('.', '/') + '.lean'
    p = os.path.join(cache, rel.replace('/', '__'))
    if os.path.exists(p):
        return open(p, encoding='utf-8').read()
    for _ in range(2):
        try:
            req = urllib.request.Request(RAW + rel, headers={'User-Agent': 'curl/8'})
            t = urllib.request.urlopen(req, timeout=60).read().decode('utf-8')
            open(p, 'w', encoding='utf-8').write(t)
            return t
        except Exception as e:
            err = e
    return None
imp_re = re.compile(r'^\s*(?:(?:public|private|meta)\s+)*import\s+(?:(?:all|runtime)\s+)?(.+)$', re.M)
def strip_comments(s):
    s = re.sub(r'/-.*?-/', lambda m: '\n' * m.group(0).count('\n'), s, flags=re.S)
    return re.sub(r'--[^\n]*', '', s)
def imports(t):
    t = strip_comments(t)   # ignore import-looking lines inside comments
    return [x for line in imp_re.findall(t) for x in line.split() if not x.startswith('--')]
start = ['OAI.Geometry.SmoothPoincare', 'ComparatorChallenges.SmoothPoincare']
seen, ext, missing = {}, set(), []
frontier = ['OAI.Geometry.SmoothPoincare']
with cf.ThreadPoolExecutor(12) as ex:
    while frontier:
        res = list(ex.map(lambda m: (m, get(m)), frontier))
        nxt = []
        for m, t in res:
            if t is None:
                missing.append(m); continue
            seen[m] = t
            for i in imports(t):
                if i.split('.')[0] == 'OAI':
                    if i not in seen and i not in nxt: nxt.append(i)
                else:
                    ext.add(i.split('.')[0] if '.' in i else i)
        frontier = [x for x in nxt if x not in seen]
pat = {k: re.compile(p) for k, p in {
    'sorry': r'\bsorry\b', 'admit': r'\badmit\b', 'axiom': r'\baxiom\b',
    'opaque': r'\bopaque\b', 'native_decide': r'\bnative_decide\b', 'unsafe': r'\bunsafe\b',
    'implemented_by': r'\bimplemented_by\b', 'sorryAx': r'sorryAx', 'ofReduceBool': r'ofReduceBool', 'extern': r'@\[extern'}.items()}
lines = [f"# A2 import closure of OAI.Geometry.SmoothPoincare @ {SHA}",
         f"# scanned {time.strftime('%Y-%m-%dT%H:%M:%S%z')}; fetched via raw.githubusercontent.com; comments stripped before grep",
         f"OAI modules reached: {len(seen)}; unfetchable: {missing}",
         f"non-OAI top-level import roots: {sorted(ext)}", ""]
tot = {k: 0 for k in pat}; nlines = 0; hits = []
for m in sorted(seen):
    t = strip_comments(seen[m]); nlines += seen[m].count('\n')
    for k, r in pat.items():
        for mo in r.finditer(t):
            tot[k] += 1
            ln = t.count('\n', 0, mo.start()) + 1
            hits.append(f"{k}\t{m}\tline {ln}\t{t.splitlines()[ln-1].strip()[:120]}")
lines.append(f"total lines in closure: {nlines}")
lines.append("hit counts (outside comments): " + ", ".join(f"{k}={v}" for k, v in tot.items()))
lines.append("")
lines += hits if hits else ["(no hits)"]
lines.append("")
lines.append("# modules (sorted)")
lines += sorted(seen)
open(out, 'w').write('\n'.join(lines) + '\n')
print('\n'.join(lines[:12]))
