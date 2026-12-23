#!/usr/bin/env bash
# Run inside x2-sim. SSH reads the password from the terminal.
set -euo pipefail
if [[ ! -f /.dockerenv ]]; then
    echo '请在 x2-sim 容器内运行'
    exit 1
fi
mkdir -p /x2_data/missions
umask 077
report=$(mktemp /x2_data/missions/official-tour.XXXXXX)
trap 'rm -f "$report"' EXIT
ssh -o StrictHostKeyChecking=yes -o ConnectTimeout=6 -p 22 agi@10.0.1.40 'python3 -B -' > "$report" <<'PY'
import ast
import base64
import json
import pathlib
import re
import sqlite3

Path = pathlib.Path
root = Path('/agibot/software/app_proxy/bin/local_app_proxy/lib/python3.10/site-packages/local_app_proxy')
report = {'descriptors': {}, 'schemas': {}, 'sources': {}, 'log': [], 'errors': []}
for path in sorted((root / 'task_engine').glob('*_pb2.py')):
    try:
        code = ast.parse(path.read_text())
        for node in ast.walk(code):
            if isinstance(node, ast.Call) and getattr(node.func, 'attr', '') == 'AddSerializedFile':
                value = ast.literal_eval(node.args[0])
                report['descriptors'][path.name] = base64.b64encode(value).decode()
            if isinstance(node, ast.keyword) and node.arg == 'serialized_pb':
                value = ast.literal_eval(node.value)
                report['descriptors'][path.name] = base64.b64encode(value).decode()
    except (ValueError, SyntaxError, OSError) as exc:
        report['errors'].append(str(exc))
for db in ('TaskWorker/task_worker.db', 'robot_proxy/tasks.db'):
    path = Path('/agibot/data/var') / db
    try:
        conn = sqlite3.connect(path.as_uri()+'?mode=ro', uri=True, timeout=1)
        try:
            conn.execute('PRAGMA query_only=ON')
            report['schemas'][db] = dict(conn.execute(
                "SELECT name, sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"))
        finally:
            conn.close()
    except sqlite3.Error as exc:
        report['errors'].append(db + ' ' + str(exc))
pattern = re.compile(r'fix_?line_?intro|TaskMasterRequest|TaskMasterResponse|/task_master/(request|response)|task_engine.+pb2', re.I)
for path in root.rglob('*.py'):
    if path.name.endswith('_pb2.py'):
        continue
    try:
        lines = path.read_text(errors='replace').splitlines()
    except OSError:
        continue
    hits = [i for i,line in enumerate(lines) if pattern.search(line)]
    if hits:
        indices = sorted({j for i in hits for j in range(max(0,i-3),min(len(lines),i+6))})
        report['sources'][str(path.relative_to(root))] = [
            [j+1, lines[j][:400]] for j in indices[:300]
            if not re.search('password|secret|token|authorization|api_key',lines[j],re.I)]
log = Path('/agibot/data/log/log_20261221_163504/task_manager/task_manager.log_1_20261221_164712')
try:
    with log.open(errors='replace') as stream:
        keep = False
        for line in stream:
            if line.startswith('[2026-12-21 '):
                stamp = line[12:20]
                if stamp > '16:39:57':
                    break
                keep = '16:39:41' <= stamp <= '16:39:43' or '16:39:55' <= stamp <= '16:39:57'
            if keep and not re.search('password|secret|token|authorization|api_key', line,re.I):
                report['log'].append(line.rstrip()[:1500])
except OSError as exc:
    report['errors'].append(str(exc))
print(json.dumps(report,ensure_ascii=False))
PY
python3 - "$report" <<'PY'
import json,sys
with open(sys.argv[1]) as f:
    report=json.load(f)
for key in ('descriptors','schemas','sources','log'):
    print(key,len(report[key]))
for error in report['errors']:
    print(error)
PY
mv "$report" /x2_data/missions/official-tour.json
echo '采集完成，已保存到 /x2_data/missions/official-tour.json'
