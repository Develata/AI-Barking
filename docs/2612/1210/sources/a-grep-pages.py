#!/usr/bin/env python3
"""A 组小工具：按 pdftotext -layout 的输出（\\f 分页）定位关键词所在页码。
用法：python3 a-grep-pages.py <file.txt> <正则> [-C 行数]
输出：每条命中前的页号（1 起）、行号与该行内容。
"""
import re
import sys

path, pat = sys.argv[1], sys.argv[2]
ctx = 0
if "-C" in sys.argv:
    ctx = int(sys.argv[sys.argv.index("-C") + 1])
text = open(path, encoding="utf-8", errors="replace").read()
pages = text.split("\f")
rx = re.compile(pat, re.I)
for pno, page in enumerate(pages, 1):
    lines = page.splitlines()
    for i, line in enumerate(lines):
        if rx.search(line):
            lo, hi = max(0, i - ctx), min(len(lines), i + ctx + 1)
            for j in range(lo, hi):
                mark = ">" if j == i else " "
                print(f"p{pno:>3} L{j+1:<4} {mark} {lines[j]}")
            if ctx:
                print("-" * 60)
