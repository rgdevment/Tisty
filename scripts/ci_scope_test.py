#!/usr/bin/env python3
"""Unit tests for scripts/ci_scope.py."""

from __future__ import annotations

import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_scope


class ClassifyTest(unittest.TestCase):
    def test_pure_markdown_only_runs_markdown(self) -> None:
        scope, unclassified = ci_scope.classify(["README.md", "docs/RELEASING.md"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["markdown"])
        for flag in ci_scope.FLAGS:
            if flag != "markdown":
                self.assertFalse(scope[flag], f"unexpected {flag}=True for pure markdown")

    def test_guide_markdown_runs_markdown_and_guide_static_only(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/src-tauri/resources/guide/en/guide.md"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["markdown"])
        self.assertTrue(scope["guide_static"])
        self.assertFalse(scope["guide_journey"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["window"])
        self.assertFalse(scope["engines"])
        self.assertFalse(scope["installer"])

    def test_news_json_runs_news_data_only_without_os_or_installer(self) -> None:
        for event in ("pull_request", "push"):
            scope, unclassified = ci_scope.classify(
                ["app/src/news.json", "docs/RELEASING.md", "app/src-tauri/resources/guide/es/guia.md"],
                event,
            )
            self.assertEqual(unclassified, [])
            self.assertTrue(scope["news_data"])
            self.assertTrue(scope["markdown"])
            self.assertTrue(scope["guide_static"])
            self.assertFalse(scope["rust"])
            self.assertFalse(scope["rust_os"])
            self.assertFalse(scope["window"])
            self.assertFalse(scope["engines"])
            self.assertFalse(scope["window_native"])
            self.assertFalse(scope["installer"])

    def test_locales_json_runs_locales_data_and_guide_static_only(self) -> None:
        scope, unclassified = ci_scope.classify(["locales/es/app.json"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["locales_data"])
        self.assertTrue(scope["guide_static"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["rust_os"])
        self.assertFalse(scope["engines"])
        self.assertFalse(scope["window_native"])
        self.assertFalse(scope["installer"])

    def test_isolated_crate_pr_stays_on_linux_and_promotes_on_push(self) -> None:
        pr_scope, unclassified = ci_scope.classify(["crates/tisty-nl/src/lib.rs"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(pr_scope["rust"])
        self.assertTrue(pr_scope["rust_fmt"])
        self.assertFalse(pr_scope["rust_os"])
        self.assertFalse(pr_scope["installer"])
        self.assertFalse(pr_scope["window"])

        push_scope, _ = ci_scope.classify(["crates/tisty-nl/src/lib.rs"], "push")
        self.assertTrue(push_scope["rust"])
        self.assertTrue(push_scope["rust_os"])
        self.assertTrue(push_scope["installer"])

    def test_core_crate_runs_os_matrix_and_journey_without_installer_on_pr(self) -> None:
        scope, unclassified = ci_scope.classify(["crates/tisty-core/src/lib.rs"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertTrue(scope["rust_os"])
        self.assertTrue(scope["guide_journey"])
        self.assertFalse(scope["installer"])
        self.assertFalse(scope["window"])

    def test_tauri_host_triggers_installer_and_native(self) -> None:
        scope, unclassified = ci_scope.classify(["app/src-tauri/tauri.conf.json"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_os"])
        self.assertTrue(scope["installer"])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["engines"])
        self.assertTrue(scope["window_native"])

    def test_npm_lockfile_runs_linux_engines_and_notices_without_macos_on_pr(self) -> None:
        scope, unclassified = ci_scope.classify(["package-lock.json"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["deps_npm"])
        self.assertTrue(scope["notices"])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["engines"])
        self.assertTrue(scope["markdown"])
        self.assertFalse(scope["window_native"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["installer"])

    def test_compile_embedded_markdown_triggers_rust_and_guide(self) -> None:
        ref_scope, unclassified = ci_scope.classify(
            ["crates/tisty-markdown/reference/en.md"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(ref_scope["markdown"])
        self.assertTrue(ref_scope["rust"])
        self.assertTrue(ref_scope["engines"])
        self.assertTrue(ref_scope["window_native"])
        self.assertTrue(ref_scope["guide_static"])

        help_scope, unclassified = ci_scope.classify(["docs/help/_Sidebar.md"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(help_scope["markdown"])
        self.assertTrue(help_scope["rust"])
        self.assertTrue(help_scope["rust_os"])
        self.assertTrue(help_scope["installer"])

    def test_cargo_lock_triggers_engines_for_placing_example(self) -> None:
        scope, unclassified = ci_scope.classify(["Cargo.lock"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["engines"])
        self.assertTrue(scope["deps_rust"])

    def test_css_and_editor_trigger_window_native(self) -> None:
        for path in ("app/src/index.css", "packages/tisty-editor/src/read.ts", "packages/tisty-sheet/src/page.css"):
            scope, unclassified = ci_scope.classify([path], "pull_request")
            self.assertEqual(unclassified, [])
            self.assertTrue(scope["window"], path)
            self.assertTrue(scope["engines"], path)
            self.assertTrue(scope["window_native"], path)

    def test_pure_js_logic_skips_window_native_on_pr_and_promotes_on_push(self) -> None:
        pr_scope, unclassified = ci_scope.classify(["app/src/state.ts"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(pr_scope["window"])
        self.assertTrue(pr_scope["engines"])
        self.assertFalse(pr_scope["window_native"])
        self.assertFalse(pr_scope["installer"])

        push_scope, _ = ci_scope.classify(["app/src/state.ts"], "push")
        self.assertTrue(push_scope["window_native"])
        self.assertTrue(push_scope["installer"])

    def test_non_ci_workflow_only_sets_workflows(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/release.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["workflows"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["window"])

    def test_ci_workflow_escalates_all(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/ci.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertEqual(scope, ci_scope.full_scope())

    def test_unknown_path_escalates_conservatively(self) -> None:
        scope, unclassified = ci_scope.classify(["brand-new-dir/thing.xyz"], "pull_request")
        self.assertEqual(unclassified, ["brand-new-dir/thing.xyz"])
        self.assertEqual(scope, ci_scope.full_scope())

    def test_empty_paths_or_unknown_event_escalates(self) -> None:
        scope, _ = ci_scope.classify([], "push")
        self.assertEqual(scope, ci_scope.full_scope())
        scope2, _ = ci_scope.classify(["README.md"], "workflow_dispatch")
        self.assertEqual(scope2, ci_scope.full_scope())

    def test_every_tracked_file_in_repo_is_classified(self) -> None:
        repo_root = Path(__file__).resolve().parent.parent
        res = subprocess.run(
            ["git", "-C", str(repo_root), "ls-files", "-z"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=True,
        )
        tracked = [line for line in res.stdout.split("\0") if line]
        _, unclassified = ci_scope.classify(tracked, "pull_request")
        self.assertEqual(
            unclassified,
            [],
            f"tracked files not classified by ci_scope.py: {unclassified[:10]}",
        )


if __name__ == "__main__":
    unittest.main()
