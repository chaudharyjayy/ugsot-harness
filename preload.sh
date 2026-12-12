#!/bin/bash
# Preload entire assignment: dump all questions + options in one pass
cd ~/scripts/ugsot-harness
rm -f /tmp/ugsot_preload.json
echo '{"questions":[' > /tmp/ugsot_preload.json
for i in $(seq 1 17); do
  ./ugsot quiz 2>/dev/null > /tmp/q.txt
  ./ugsot options 2>/dev/null > /tmp/o.txt
  python3 - "$i" <<'PY'
import json, sys, re
i = int(sys.argv[1])
q = open('/tmp/q.txt').read().strip()
o = open('/tmp/o.txt').read().strip()
if not q or 'QUESTION' not in q:
    sys.exit(0)
entry = {"n": i, "q": q, "opts": o}
with open('/tmp/ugsot_preload.json') as f:
    try: data = json.load(f)
    except: return
data['questions'].append(entry)
