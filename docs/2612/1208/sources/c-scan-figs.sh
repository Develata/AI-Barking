#!/bin/zsh
# 分块扫描报告页，找各图在 700 CSS px 宽版式下的纵向位置（输出到临时目录）
# 用法：REPO=<仓库根> TMPDIR_SCRATCH=<临时目录> ./c-scan-figs.sh
export BARKING_CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
B=$REPO/tools/barking/target/release/barking
OUT=$TMPDIR_SCRATCH/scan
mkdir -p $OUT
run(){ $B shot docs/2612/1208 c page "https://openrouter.ai/state-of-ai/2026" scan$1 --skip $1 --height 2800 > $OUT/scan$1.txt 2>&1; }
cd $REPO
for s in 3000 5700 8400 11100 13800 16500 19200 21900 24600 27300 30000 32700 35400 38100 40800 43500 46200 48900 51600 54300 57000; do
  run $s &
  while [ $(jobs -r | wc -l) -ge 4 ]; do sleep 1; done
done
wait
echo done > $OUT/done
