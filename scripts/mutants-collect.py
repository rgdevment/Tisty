#!/usr/bin/env python3
"""Collect the latest weekly Mon-Sat mutation sweep artifacts for Sunday scoring."""

from __future__ import annotations

import datetime as dt
import io
import json
import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

ARTIFACT_RE = re.compile(r"^(mutants-tisty-[a-z0-9-]+|mutants-window-[0-9]+)$")


def parse_iso(stamp: str) -> dt.datetime:
    return dt.datetime.fromisoformat(stamp.replace("Z", "+00:00"))


def gh_json(endpoint: str) -> object:
    res = subprocess.run(
        ["gh", "api", endpoint],
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(res.stdout)


def gh_bytes(endpoint: str) -> bytes:
    res = subprocess.run(
        ["gh", "api", endpoint],
        capture_output=True,
        check=True,
    )
    return res.stdout


def main() -> int:
    repo = os.environ["GH_REPO"]
    branch = os.environ.get("BRANCH", "main")
    max_age_days = int(os.environ.get("MAX_AGE_DAYS", "8"))
    cutoff = dt.datetime.now(dt.timezone.utc) - dt.timedelta(days=max_age_days)

    runs_payload = gh_json(
        f"/repos/{repo}/actions/workflows/mutants-sweep.yml/runs?branch={branch}&per_page=30"
    )
    runs = runs_payload.get("workflow_runs", [])

    picked: dict[str, tuple[int, str]] = {}
    for run in runs:
        created = parse_iso(run["created_at"])
        if created < cutoff:
            continue
        if run.get("status") != "completed":
            continue
        run_id = run["id"]
        arts_payload = gh_json(f"/repos/{repo}/actions/runs/{run_id}/artifacts?per_page=100")
        for art in arts_payload.get("artifacts", []):
            name = art.get("name", "")
            if art.get("expired") or not ARTIFACT_RE.match(name):
                continue
            if name not in picked:
                picked[name] = (art["id"], art["created_at"])

    crates_root = Path("crates")
    window_root = Path("window")
    crates_root.mkdir(parents=True, exist_ok=True)
    window_root.mkdir(parents=True, exist_ok=True)

    for name, (art_id, created_at) in sorted(picked.items()):
        dest = (crates_root if name.startswith("mutants-tisty-") else window_root) / name
        dest.mkdir(parents=True, exist_ok=True)
        blob = gh_bytes(f"/repos/{repo}/actions/artifacts/{art_id}/zip")
        with zipfile.ZipFile(io.BytesIO(blob)) as zf:
            zf.extractall(dest)
        print(f"collected {name} (artifact {art_id}, {created_at})")

    print(f"collected {len(picked)} weekly sweep artifact(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
