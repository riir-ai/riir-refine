#!/bin/sh
# i268 T5 — the zero-training repair baseline run (amo rig job).
# Serves Qwen3.5-0.8B-Chat-Q8_0 locally, drives the 20-task cell through
# the 5-tool loop, records episodes into the repo's real trajectory store,
# kills the server, exits with the runner's code.
set -u
cd /Users/katopz/git/riir-refine || exit 2
PORT=8090
/tmp/i268-llama-build/bin/llama-server \
  -m /Users/katopz/git/riir-train/data/Qwen3.5-0.8B-Chat-Q8_0.gguf \
  --host 127.0.0.1 --port "$PORT" -ngl 99 --threads 6 \
  > /tmp/i268-llama-server.log 2>&1 &
SRV=$!
up=0
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do
  if curl -s -m 2 "http://127.0.0.1:$PORT/health" | grep -q '"ok"'; then
    up=1
    break
  fi
  sleep 2
done
if [ "$up" -ne 1 ]; then
  echo "llama-server did not come up; log tail:"
  tail -5 /tmp/i268-llama-server.log
  kill "$SRV" 2>/dev/null
  exit 3
fi
CARGO_TARGET_DIR=/tmp/i268-t5 /tmp/i268-t5/release/examples/repair_baseline \
  --tasks /tmp/i268-tasks/tasks.jsonl \
  --endpoint "http://127.0.0.1:$PORT/v1" \
  --model qwen3.5-0.8b-chat \
  --run-id t5-baseline \
  --max-rounds 16 \
  --store-root /Users/katopz/git/riir-refine
RC=$?
kill "$SRV" 2>/dev/null
echo "run finished rc=$RC"
exit "$RC"
