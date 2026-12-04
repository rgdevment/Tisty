#!/usr/bin/env python3
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone

MAIN = "refs/heads/main"
TAG_PREFIXES = ("refs/heads/refs/tags/", "refs/tags/")
PR_PREFIX = "refs/pull/"
LEGACY_PREFIXES = ("v0-rust-", "sccache/")
RUST_CURRENT = re.compile(r"^(v1-rust-.+)-[0-9a-f]{8}-[0-9a-f]{8}$")
AUXILIARY_PREFIXES = (
    "v1-rust-coverage-",
    "v1-rust-earlier-",
    "stryker-",
    "node-cache-",
    "earlier-cli-",
    "fuzz-corpus-",
)
PROTECTED_MARKERS = ("release-windows", "release-macos")

CEILING_BYTES = int(6.5 * 1024**3)
TARGET_BYTES = int(5.5 * 1024**3)
GRACE_SECONDS = 6 * 3600
PR_STALE_SECONDS = 24 * 3600
DEFAULT_MAX_DELETES = 200


def is_rate_limited(stderr):
    low = stderr.lower()
    return "429" in low or "rate limit" in low


def parse_ts(raw):
    return datetime.fromisoformat(raw.replace("Z", "+00:00"))


def cache_age(entry, now, field="created_at"):
    ts = entry.get(field) or entry.get("created_at")
    return (now - parse_ts(ts)).total_seconds()


def eviction_rank(entry):
    key = entry["key"]
    if any(marker in key for marker in PROTECTED_MARKERS):
        return 2
    if key.startswith(AUXILIARY_PREFIXES):
        return 0
    return 1


def plan_evictions(
    caches,
    now,
    ceiling=CEILING_BYTES,
    target=TARGET_BYTES,
    grace_seconds=GRACE_SECONDS,
    pr_stale_seconds=PR_STALE_SECONDS,
):
    tier1 = []
    evicted_ids = set()

    def mark_into(bucket, entry, reason):
        if entry["id"] not in evicted_ids:
            evicted_ids.add(entry["id"])
            bucket.append((entry, reason))

    for one in caches:
        key = one["key"]
        ref = one["ref"]
        if key.startswith(LEGACY_PREFIXES):
            mark_into(tier1, one, "legacy")
        elif ref.startswith(TAG_PREFIXES):
            mark_into(tier1, one, "tag")
        elif ref.startswith(PR_PREFIX) and cache_age(one, now, "last_accessed_at") >= pr_stale_seconds:
            mark_into(tier1, one, "stale-pr")

    # Evict largest legacy/tag entries first so a rate-limited sweep frees gigabytes immediately.
    tier1.sort(key=lambda pair: pair[0]["size_in_bytes"], reverse=True)

    tier2 = []
    households = {}
    for one in caches:
        if one["id"] in evicted_ids or one["ref"] != MAIN:
            continue
        found = RUST_CURRENT.match(one["key"])
        if found:
            households.setdefault(found.group(1), []).append(one)

    for household in households.values():
        household.sort(key=lambda one: parse_ts(one["created_at"]), reverse=True)
        for older in household[1:]:
            if cache_age(older, now, "created_at") >= grace_seconds:
                mark_into(tier2, older, "superseded")

    tier2.sort(key=lambda pair: pair[0]["size_in_bytes"], reverse=True)

    survivors = [one for one in caches if one["id"] not in evicted_ids]
    remaining = sum(one["size_in_bytes"] for one in survivors)
    tier3 = []
    tier3_triggered = False

    if remaining > ceiling:
        tier3_triggered = True
        survivors.sort(
            key=lambda one: (
                eviction_rank(one),
                parse_ts(one.get("last_accessed_at") or one["created_at"]),
            )
        )
        for one in survivors:
            if remaining <= target:
                break
            mark_into(tier3, one, "ceiling")
            remaining -= one["size_in_bytes"]

    return tier1 + tier2 + tier3, tier3_triggered


def gh(*args):
    done = subprocess.run(["gh", *args], capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"gh {' '.join(args)} failed: {done.stderr.strip()}")
    return done.stdout


def list_all_caches(repo):
    raw = gh("api", "--paginate", "--slurp", f"repos/{repo}/actions/caches?per_page=100")
    pages = json.loads(raw)
    caches = []
    for page in pages:
        caches.extend(page.get("actions_caches", []))
    return caches


def main():
    dry = os.environ.get("DRY_RUN", "").lower() == "true"
    repo = os.environ.get("GH_REPO", "")
    max_deletes = int(os.environ.get("MAX_DELETES", str(DEFAULT_MAX_DELETES)))
    if not repo:
        sys.exit("::error::GH_REPO is required")

    now = datetime.now(timezone.utc)
    caches = list_all_caches(repo)
    evictions, tier3 = plan_evictions(caches, now)

    if tier3:
        print(f"::warning::cache footprint exceeded {CEILING_BYTES // (1024**2)} MB; applying emergency LRU eviction")

    if not evictions:
        total_mb = sum(one["size_in_bytes"] for one in caches) // (1024**2)
        print(f"nothing to sweep ({len(caches)} cache(s), {total_mb} MB)")
        return

    batch = evictions if dry else evictions[:max_deletes]
    deferred = 0 if dry else max(0, len(evictions) - len(batch))

    freed = 0
    swept = 0
    failed = []
    for idx, (one, reason) in enumerate(batch):
        mb = one["size_in_bytes"] // (1024**2)
        print(f"  [{reason:10s}] {mb:>5} MB  {one['ref']}  {one['key']}")
        if dry:
            freed += one["size_in_bytes"]
            swept += 1
            continue
        done = subprocess.run(
            ["gh", "api", "-X", "DELETE", f"repos/{repo}/actions/caches/{one['id']}"],
            capture_output=True,
            text=True,
        )
        if done.returncode == 0:
            freed += one["size_in_bytes"]
            swept += 1
        elif "404" in done.stderr or "Not Found" in done.stderr:
            print(f"         evicted before we got to it: {one['key']}")
            swept += 1
        elif is_rate_limited(done.stderr):
            deferred += len(batch) - idx
            print(f"::warning::hit GitHub API rate limit after {swept} delete(s); deferring remaining {deferred}")
            break
        else:
            failed.append(f"{one['key']}: {done.stderr.strip()}")

    said = "would sweep" if dry else "swept"
    print(f"::notice::{said} {swept} cache(s), {freed // (1024**2)} MB")
    if deferred:
        print(f"::notice::deferred {deferred} cache(s) to the next sweep to stay under API limits")
    if failed:
        sys.exit("::error::" + "; ".join(failed))


if __name__ == "__main__":
    main()
