import io
import json
import os
import sys
import unittest
from contextlib import redirect_stdout
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generations

NOW = datetime(2026, 12, 4, 18, 0, 0, tzinfo=timezone.utc)
GB = 1024**3
MB = 1024**2


def iso(dt):
    return dt.isoformat().replace("+00:00", "Z")


def entry(
    cache_id,
    key,
    ref=generations.MAIN,
    size=100 * MB,
    created_hours_ago=12,
    accessed_hours_ago=None,
):
    created = NOW - timedelta(hours=created_hours_ago)
    item = {
        "id": cache_id,
        "key": key,
        "ref": ref,
        "size_in_bytes": size,
        "created_at": iso(created),
    }
    if accessed_hours_ago is not None:
        item["last_accessed_at"] = iso(NOW - timedelta(hours=accessed_hours_ago))
    return item


class PlanEvictionsTest(unittest.TestCase):
    def test_tier1_evicts_legacy_prefixes_on_any_ref_largest_first(self):
        caches = [
            entry(1, "v0-rust-linux-abc", ref=generations.MAIN, size=200 * MB),
            entry(2, "sccache/windows-def", ref="refs/heads/feat/x", size=900 * MB),
            entry(3, "v0-rust-macos-ghi", ref="refs/pull/10/merge", size=500 * MB),
            entry(4, "v1-rust-workspace-aaaaaaaa-bbbbbbbb", ref=generations.MAIN, size=800 * MB),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(2, "legacy"), (3, "legacy"), (1, "legacy")],
        )

    def test_tier1_evicts_tag_refs(self):
        caches = [
            entry(1, "v1-rust-release-linux-11111111-22222222", ref="refs/heads/refs/tags/v1.0.0", size=300 * MB),
            entry(2, "v1-rust-release-macos-11111111-22222222", ref="refs/tags/v1.0.0", size=600 * MB),
            entry(3, "v1-rust-workspace-11111111-22222222", ref=generations.MAIN, size=400 * MB),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(2, "tag"), (1, "tag")],
        )

    def test_tier1_evicts_stale_pr_refs_and_keeps_fresh_pr_refs(self):
        caches = [
            entry(1, "v1-rust-workspace-11111111-22222222", ref="refs/pull/1/merge", accessed_hours_ago=24),
            entry(2, "v1-rust-workspace-33333333-44444444", ref="refs/pull/2/merge", accessed_hours_ago=30),
            entry(3, "v1-rust-workspace-55555555-66666666", ref="refs/pull/3/merge", accessed_hours_ago=23.9),
            entry(4, "v1-rust-workspace-77777777-88888888", ref="refs/pull/4/merge", created_hours_ago=25, accessed_hours_ago=None),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        evicted_ids = {item["id"]: reason for item, reason in evictions}
        self.assertEqual(evicted_ids, {1: "stale-pr", 2: "stale-pr", 4: "stale-pr"})

    def test_tier2_superseded_rust_households_respect_grace_window(self):
        caches = [
            entry(1, "v1-rust-workspace-aaaa1111-bbbb2222", size=300 * MB, created_hours_ago=1),
            entry(2, "v1-rust-workspace-cccc3333-dddd4444", size=500 * MB, created_hours_ago=5.9),
            entry(3, "v1-rust-workspace-eeee5555-ffff6666", size=400 * MB, created_hours_ago=6),
            entry(4, "v1-rust-workspace-1111aaaa-2222bbbb", size=700 * MB, created_hours_ago=12),
            entry(5, "v1-rust-workspace-9999aaaa-8888bbbb", ref="refs/heads/feat/a", size=700 * MB, created_hours_ago=20),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(4, "superseded"), (3, "superseded")],
        )

    def test_tier2_isolates_per_os_workspace_and_earlier_households(self):
        caches = [
            entry(1, "v1-rust-workspace-Windows-Windows_NT-x64-aaaa1111-bbbb2222", size=900 * MB, created_hours_ago=24),
            entry(2, "v1-rust-workspace-macOS-Darwin-arm64-cccc3333-dddd4444", size=350 * MB, created_hours_ago=12),
            entry(3, "v1-rust-workspace-Linux-Linux-x64-eeee5555-ffff6666", size=500 * MB, created_hours_ago=1),
            entry(4, "v1-rust-earlier-Windows-Windows_NT-x64-11112222-33334444", size=400 * MB, created_hours_ago=36),
            entry(5, "v1-rust-earlier-macOS-Darwin-arm64-55556666-77778888", size=350 * MB, created_hours_ago=2),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual(evictions, [])

    def test_tier2_does_not_treat_node_cache_on_main_as_superseded(self):
        caches = [
            entry(1, "node-cache-linux-11111111", size=200 * MB, created_hours_ago=2),
            entry(2, "node-cache-linux-22222222", size=200 * MB, created_hours_ago=10),
            entry(3, "node-cache-linux-33333333", size=200 * MB, created_hours_ago=48),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual(evictions, [])

    def test_tier3_evicts_by_rank_and_lru_until_remaining_reaches_target(self):
        caches = [
            entry(1, "v1-rust-release-windows-11111111-22222222", size=2 * GB, accessed_hours_ago=100),
            entry(2, "v1-rust-release-macos-11111111-22222222", size=2 * GB, accessed_hours_ago=90),
            entry(3, "v1-rust-workspace-11111111-22222222", size=1 * GB, accessed_hours_ago=10),
            entry(4, "v1-rust-crates-on-linux-11111111-22222222", size=1 * GB, accessed_hours_ago=20),
            entry(5, "v1-rust-coverage-11111111-22222222", size=600 * MB, accessed_hours_ago=5),
            entry(6, "node-cache-linux-11111111", size=600 * MB, accessed_hours_ago=30),
            entry(7, "stryker-core-11111111", size=600 * MB, accessed_hours_ago=15),
        ]
        # Total = 7.8 GB > 6.5 GB ceiling; target = 5.5 GB -> need to free at least 2.3 GB.
        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertTrue(tier3)
        # Rank 0 oldest first: 6 (600MB), 7 (600MB), 5 (600MB) = 1.8 GB freed (6.0 GB left > 5.5 GB).
        # Next rank 1 oldest first: 4 (1 GB) = 2.8 GB freed (5.0 GB left <= 5.5 GB), stops before 3, 2, 1.
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(6, "ceiling"), (7, "ceiling"), (5, "ceiling"), (4, "ceiling")],
        )

    def test_tier3_protects_release_entries_until_rank0_and_rank1_exhausted(self):
        caches = [
            entry(1, "v1-rust-release-windows-11111111-22222222", size=3 * GB, accessed_hours_ago=200),
            entry(2, "v1-rust-release-macos-11111111-22222222", size=3 * GB, accessed_hours_ago=100),
            entry(3, "v1-rust-workspace-11111111-22222222", size=1 * GB, accessed_hours_ago=1),
            entry(4, "fuzz-corpus-11111111", size=500 * MB, accessed_hours_ago=2),
        ]
        # Total = 7.5 GB > 6.5 GB; target = 5.5 GB.
        # Evict rank 0 (4: 500 MB -> 7.0 GB), rank 1 (3: 1 GB -> 6.0 GB), then oldest rank 2 (1: 3 GB -> 3.0 GB <= 5.5 GB).
        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertTrue(tier3)
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(4, "ceiling"), (3, "ceiling"), (1, "ceiling")],
        )

    def test_tier3_falls_back_to_created_at_when_last_accessed_missing(self):
        caches = [
            entry(1, "v1-rust-release-windows-11111111-22222222", size=5 * GB, created_hours_ago=200, accessed_hours_ago=1),
            entry(2, "node-cache-older-11111111", size=1 * GB, created_hours_ago=48, accessed_hours_ago=None),
            entry(3, "node-cache-newer-22222222", size=1 * GB, created_hours_ago=12, accessed_hours_ago=None),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertTrue(tier3)
        self.assertEqual(
            [(item["id"], reason) for item, reason in evictions],
            [(2, "ceiling"), (3, "ceiling")],
        )

    def test_tier3_does_not_trigger_when_tier1_and_tier2_bring_total_under_ceiling(self):
        caches = [
            entry(1, "v0-rust-old", size=2 * GB),
            entry(2, "v1-rust-workspace-11111111-22222222", size=5 * GB, created_hours_ago=1),
        ]

        evictions, tier3 = generations.plan_evictions(caches, NOW)

        self.assertFalse(tier3)
        self.assertEqual([(item["id"], reason) for item, reason in evictions], [(1, "legacy")])


class MainBehaviorTest(unittest.TestCase):
    def _completed(self, returncode=0, stdout="", stderr=""):
        return mock.Mock(returncode=returncode, stdout=stdout, stderr=stderr)

    def _list_response(self, caches):
        return self._completed(stdout=json.dumps([{"actions_caches": caches}]))

    def test_dry_run_never_calls_delete(self):
        caches = [
            entry(10, "v0-rust-old-a", size=100 * MB),
            entry(11, "v0-rust-old-b", size=200 * MB),
        ]
        calls = []

        def fake_run(cmd, **kwargs):
            calls.append(cmd)
            if "DELETE" in cmd:
                raise AssertionError("DELETE must not be called in DRY_RUN")
            return self._list_response(caches)

        env = {"GH_REPO": "owner/repo", "DRY_RUN": "true", "MAX_DELETES": "1"}
        out = io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(
            generations.subprocess, "run", side_effect=fake_run
        ), redirect_stdout(out):
            generations.main()

        self.assertEqual(len(calls), 1)
        self.assertIn("::notice::would sweep 2 cache(s), 300 MB", out.getvalue())

    def test_max_deletes_caps_deletes_and_logs_deferred(self):
        caches = [
            entry(10, "v0-rust-old-a", size=100 * MB),
            entry(11, "v0-rust-old-b", size=200 * MB),
            entry(12, "v0-rust-old-c", size=300 * MB),
        ]
        delete_cmds = []

        def fake_run(cmd, **kwargs):
            if "DELETE" in cmd:
                delete_cmds.append(cmd)
                return self._completed()
            return self._list_response(caches)

        env = {"GH_REPO": "owner/repo", "DRY_RUN": "false", "MAX_DELETES": "2"}
        out = io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(
            generations.subprocess, "run", side_effect=fake_run
        ), redirect_stdout(out):
            generations.main()

        self.assertEqual(
            delete_cmds,
            [
                ["gh", "api", "-X", "DELETE", "repos/owner/repo/actions/caches/12"],
                ["gh", "api", "-X", "DELETE", "repos/owner/repo/actions/caches/11"],
            ],
        )
        output = out.getvalue()
        self.assertIn("::notice::swept 2 cache(s), 500 MB", output)
        self.assertIn("::notice::deferred 1 cache(s) to the next sweep to stay under API limits", output)

    def test_404_not_found_is_treated_as_already_evicted(self):
        caches = [
            entry(10, "v0-rust-old-a", size=100 * MB),
            entry(11, "v0-rust-old-b", size=200 * MB),
        ]

        def fake_run(cmd, **kwargs):
            if "DELETE" in cmd:
                if cmd[-1].endswith("/11"):
                    return self._completed(returncode=1, stderr="gh: Not Found (HTTP 404)")
                return self._completed()
            return self._list_response(caches)

        env = {"GH_REPO": "owner/repo"}
        out = io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(
            generations.subprocess, "run", side_effect=fake_run
        ), redirect_stdout(out):
            generations.main()

        output = out.getvalue()
        self.assertIn("evicted before we got to it: v0-rust-old-b", output)
        self.assertIn("::notice::swept 2 cache(s), 100 MB", output)

    def test_non_404_delete_error_exits_nonzero(self):
        caches = [entry(10, "v0-rust-old-a", size=100 * MB)]

        def fake_run(cmd, **kwargs):
            if "DELETE" in cmd:
                return self._completed(returncode=1, stderr="HTTP 500 Internal Server Error")
            return self._list_response(caches)

        env = {"GH_REPO": "owner/repo"}
        out = io.StringIO()
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(
            generations.subprocess, "run", side_effect=fake_run
        ), redirect_stdout(out):
            with self.assertRaises(SystemExit) as ctx:
                generations.main()

        self.assertIn("v0-rust-old-a: HTTP 500 Internal Server Error", str(ctx.exception))

    def test_list_all_caches_merges_multiple_pages(self):
        pages = [
            {"actions_caches": [entry(1, "v1-rust-a-11111111-22222222")]},
            {"actions_caches": [entry(2, "v1-rust-b-33333333-44444444")]},
        ]
        with mock.patch.object(
            generations.subprocess, "run", return_value=self._completed(stdout=json.dumps(pages))
        ):
            found = generations.list_all_caches("owner/repo")

        self.assertEqual([one["id"] for one in found], [1, 2])

    def test_missing_repo_exits_nonzero(self):
        with mock.patch.dict(os.environ, {}, clear=True):
            with self.assertRaises(SystemExit) as ctx:
                generations.main()
        self.assertIn("GH_REPO is required", str(ctx.exception))

    def test_empty_evictions_prints_summary_without_deleting(self):
        caches = [entry(1, "v1-rust-workspace-Linux-11111111-22222222", size=500 * MB, created_hours_ago=1)]
        out = io.StringIO()
        with mock.patch.dict(os.environ, {"GH_REPO": "owner/repo"}, clear=True), mock.patch.object(
            generations.subprocess, "run", return_value=self._list_response(caches)
        ) as run_mock, redirect_stdout(out):
            generations.main()

        self.assertEqual(run_mock.call_count, 1)
        self.assertIn("nothing to sweep (1 cache(s), 500 MB)", out.getvalue())

    def test_tier3_warning_emitted_in_main(self):
        caches = [
            entry(1, "v1-rust-release-windows-11111111-22222222", size=6 * GB, accessed_hours_ago=1),
            entry(2, "node-cache-linux-11111111", size=1 * GB, accessed_hours_ago=20),
        ]
        out = io.StringIO()
        with mock.patch.dict(os.environ, {"GH_REPO": "owner/repo", "DRY_RUN": "true"}, clear=True), mock.patch.object(
            generations.subprocess, "run", return_value=self._list_response(caches)
        ), redirect_stdout(out):
            generations.main()

        self.assertIn("::warning::cache footprint exceeded", out.getvalue())

    def test_rate_limit_stops_loop_gracefully_and_defers_remaining(self):
        caches = [
            entry(10, "v0-rust-a", size=300 * MB),
            entry(11, "v0-rust-b", size=200 * MB),
            entry(12, "v0-rust-c", size=100 * MB),
        ]
        delete_calls = []

        def fake_run(cmd, **kwargs):
            if "DELETE" in cmd:
                delete_calls.append(cmd)
                if len(delete_calls) == 2:
                    return self._completed(returncode=1, stderr="gh: You have exceeded a secondary rate limit (HTTP 403)")
                return self._completed()
            return self._list_response(caches)

        out = io.StringIO()
        with mock.patch.dict(os.environ, {"GH_REPO": "owner/repo", "MAX_DELETES": "10"}, clear=True), mock.patch.object(
            generations.subprocess, "run", side_effect=fake_run
        ), redirect_stdout(out):
            generations.main()

        self.assertEqual(len(delete_calls), 2)
        output = out.getvalue()
        self.assertIn("::warning::hit GitHub API rate limit after 1 delete(s); deferring remaining 2", output)
        self.assertIn("::notice::swept 1 cache(s), 300 MB", output)
        self.assertIn("::notice::deferred 2 cache(s) to the next sweep to stay under API limits", output)


if __name__ == "__main__":
    unittest.main()
