"""Capture wrist RGB snapshots on PC2 and save the results on the host."""

import argparse
import base64
from datetime import datetime
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
from tempfile import TemporaryDirectory
from uuid import uuid4


# The replacement D405 is physically mounted on the right wrist.
CAMERAS = {'left': '243223071283', 'right': '412622271105'}


def output_root():
    workspace = next(
        (path for path in Path(__file__).resolve().parents if (path / 'run_docker.sh').is_file()),
        Path.cwd(),
    )
    return Path(os.environ.get('X2_DATA_DIR', workspace.parent.parent / 'x2_data')).expanduser() / 'out'


def fetch_frames(host, sides):
    worker = Path(__file__).with_name('pc2_capture.py').read_bytes()
    remote = shlex.join(['timeout', '18s', 'python3', '-u', '-', *(CAMERAS[s] for s in sides)])
    command = [
        'ssh', '-T', '-o', 'ConnectTimeout=5', '-o', 'NumberOfPasswordPrompts=1',
        '--', host, remote,
    ]
    result = subprocess.run(command, input=worker, stdout=subprocess.PIPE, timeout=65)
    if result.returncode:
        raise RuntimeError(f'PC2 capture failed (SSH exit {result.returncode})')

    frames = json.loads(result.stdout)
    if [frame['serial'] for frame in frames] != [CAMERAS[side] for side in sides]:
        raise RuntimeError('PC2 returned an unexpected camera serial number or frame count')
    return frames


def save_frames(frames, sides, output_dir):
    output_dir = output_dir.expanduser().resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    timestamp = datetime.now().astimezone()
    session = output_dir / f'{timestamp:%Y%m%d_%H%M%S}_{uuid4().hex[:8]}'
    metadata = {'saved_on_host': timestamp.isoformat(), 'frames': []}

    # A failed or incomplete transfer must not leave a session that looks complete.
    with TemporaryDirectory(dir=output_dir) as temporary:
        staging = Path(temporary) / 'session'
        staging.mkdir()
        for side, frame in zip(sides, frames):
            data = base64.b64decode(frame['jpeg'], validate=True)
            if not data.startswith(b'\xff\xd8') or not data.endswith(b'\xff\xd9'):
                raise ValueError(f'Invalid JPEG for {side} wrist')
            filename = f'{side}_{frame["serial"]}.jpg'
            (staging / filename).write_bytes(data)
            metadata['frames'].append({
                **{key: value for key, value in frame.items() if key != 'jpeg'},
                'side': side,
                'file': filename,
            })

        (staging / 'metadata.json').write_text(
            json.dumps(metadata, indent=2) + '\n', encoding='utf-8'
        )
        staging.rename(session)
    return session, metadata


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', default='agi@10.0.1.41', help='SSH destination for PC2')
    parser.add_argument('--side', choices=('both', *CAMERAS), default='both')
    parser.add_argument('--output-dir', type=Path, default=output_root() / 'wrist_cameras')
    args = parser.parse_args()
    sides = list(CAMERAS) if args.side == 'both' else [args.side]
    try:
        frames = fetch_frames(args.host, sides)
        session, metadata = save_frames(frames, sides, args.output_dir)
    except (OSError, RuntimeError, ValueError, TypeError, KeyError,
            subprocess.TimeoutExpired) as exc:
        print(f'Wrist snapshot failed: {exc}', file=sys.stderr)
        return 1

    for frame in metadata['frames']:
        print(f'{frame["side"]} ({frame["width"]}x{frame["height"]}): {session / frame["file"]}')
    print(f'Metadata: {session / "metadata.json"}')
    return 0
