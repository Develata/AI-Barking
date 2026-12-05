#!/usr/bin/env python3
"""A6 cross-check of the dot's claim: 'enumerated the 2^20 words in the seed's affine span, kept the
285,139 of weight 15'. Computes GF(2) rank of the 630-word seed (a-brouwer-seed.bin), the affine span
dimension, enumerates the affine span and counts weight-15 words; also reports how many of the 633
patched words lie in that span. stdlib only. Run from sources/: python3 -I a-cwc-span.py"""
def load(p):
    return [int(l,16) for l in (x.strip() for x in open(p)) if l and not l.startswith('$')]
def basis(vs):
    b=[]
    for v in vs:
        for x in b: v=min(v,v^x)
        if v: b.append(v)
    return b
seed=load('a-brouwer-seed.bin')
lin=basis(seed)
aff=basis([v^seed[0] for v in seed[1:]])
print("seed words",len(seed),"| GF(2) linear rank",len(lin),"| affine span dimension",len(aff))
# enumerate affine span seed[0] + span(aff)
import itertools
words=[seed[0]]
for g in aff:
    words+= [w^g for w in words]
print("affine span size",len(words),"distinct",len(set(words)))
w15=[w for w in words if bin(w).count('1')==15]
print("weight-15 words in affine span:",len(w15))
S=set(words)
REMOVE="A8333726 FC23D114 C98F1CB0 8159AF86 9239C395 174781F2".split()
ADD="EA8F1198 CB86A4B4 7A20D197 5258A799 DE6BC404 2AB73360 1361A9DC AB52A706 0351CFB2".split()
print("removed words in span:",sum(int(x,16) in S for x in REMOVE),"/6; added words in span:",sum(int(x,16) in S for x in ADD),"/9")
