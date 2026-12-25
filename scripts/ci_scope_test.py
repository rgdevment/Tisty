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

    def test_the_gauge_and_what_it_measures_run_the_pace_gate(self) -> None:
        for path in (
            "crates/tisty-gauge/src/sow.rs",
            "crates/tisty-gauge/budgets.json",
            "crates/tisty-core/src/store.rs",
            "crates/tisty-session/src/photo.rs",
            "app/src/marking.tsx",
            "app/scripts/engines-tick.mjs",
            "app/scripts/engines/board.tsx",
        ):
            scope, unclassified = ci_scope.classify([path], "pull_request")
            self.assertEqual(unclassified, [], path)
            self.assertTrue(scope["pace"], path)

    def test_the_guide_alone_skips_the_pace_gate(self) -> None:
        scope, _ = ci_scope.classify(["app/src-tauri/resources/guide/en/guide.md"], "pull_request")
        self.assertFalse(scope["pace"])

    def test_installer_size_check_runs_the_installer_job(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["scripts/installer-size.mjs", "scripts/installer-size.test.mjs"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["installer"])

    def test_installer_officials_check_runs_the_installer_job(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["scripts/installer-officials.mjs", "scripts/installer-officials.test.mjs"],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["installer"])

    def test_the_table_of_a_shared_library_runs_the_window_that_builds_it(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["crates/tisty-plugin/src/libraries/mermaid@12.sha256"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        for job in ("rust", "rust_os", "window", "engines"):
            self.assertTrue(scope[job], job)

    def test_what_writes_the_shared_libraries_runs_the_window_and_no_rust(self) -> None:
        scope, unclassified = ci_scope.classify(["app/scripts/libraries.mjs", "app/scripts/sharedLibraries.ts"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_the_officials_build_step_runs_installer_and_rust_os(self) -> None:
        scope, unclassified = ci_scope.classify(["app/src-tauri/build/officials.rs"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["installer"])
        self.assertTrue(scope["rust_os"])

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

    def test_locales_json_feeds_crates_and_window_so_it_runs_os_native_and_installer(self) -> None:
        scope, unclassified = ci_scope.classify(["locales/es/app.json"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["locales_data"])
        self.assertTrue(scope["guide_static"])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_os"])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["engines"])
        self.assertTrue(scope["window_native"])
        self.assertTrue(scope["installer"])

    def test_the_ideas_sheet_both_sides_read_runs_the_crates_and_the_window(self) -> None:
        scope, unclassified = ci_scope.classify(["core-plugins/ideas/tests/sheet.md"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["window"])

    def test_isolated_crate_promotes_to_os_matrix_and_installer_on_every_event(self) -> None:
        for crate in ("tisty-nl", "tisty-locales", "tisty-plugin"):
            for event in ("pull_request", "push"):
                scope, unclassified = ci_scope.classify([f"crates/{crate}/src/lib.rs"], event)
                self.assertEqual(unclassified, [])
                self.assertTrue(scope["rust"], (crate, event))
                self.assertTrue(scope["rust_fmt"], (crate, event))
                self.assertTrue(scope["rust_os"], (crate, event))
                self.assertTrue(scope["installer"], (crate, event))
                self.assertFalse(scope["window"], (crate, event))

    def test_core_crate_runs_os_matrix_journey_and_installer_on_pr(self) -> None:
        scope, unclassified = ci_scope.classify(["crates/tisty-core/src/lib.rs"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertTrue(scope["rust_os"])
        self.assertTrue(scope["guide_journey"])
        self.assertTrue(scope["installer"])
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

    def test_phone_shell_runs_rust_without_the_window(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/mobile/src-tauri/src/lib.rs", "app/mobile/debug/debug.js"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertFalse(scope["window"])

    def test_ios_tauri_config_runs_the_ios_and_android_crate_checks_without_the_window(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/mobile/src-tauri/tauri.ios.conf.json"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertFalse(scope["window"])

    def test_phone_and_ios_platform_files_run_rust_and_the_os_matrix(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "crates/tisty-platform/src/ios/facts.rs",
                "crates/tisty-platform/src/phone/identity.rs",
                "crates/tisty-carrier/src/platform/ios/mod.rs",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_os"])

    def test_phone_reminders_run_rust_and_their_manifest_the_notices(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "app/mobile/reminders/Cargo.toml",
                "app/mobile/reminders/android/src/main/java/dev/rgdevment/tisty/reminders/Alarms.kt",
                "app/mobile/reminders/ios/Package.swift",
                "app/mobile/reminders/ios/Sources/TistyReminders/RemindersPlugin.swift",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["deps_rust"])
        self.assertTrue(scope["notices"])
        self.assertFalse(scope["window"])

    def test_phone_keystore_runs_rust_and_its_manifest_the_notices(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "app/mobile/keystore/ios/Sources/TistyKeystore/KeystorePlugin.swift",
                "app/mobile/keystore/src/lib.rs",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertFalse(scope["window"])
        scope, unclassified = ci_scope.classify(["app/mobile/keystore/Cargo.toml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust"])
        self.assertTrue(scope["rust_fmt"])
        self.assertTrue(scope["deps_rust"])
        self.assertTrue(scope["notices"])
        self.assertFalse(scope["window"])

    def test_the_count_of_calls_to_the_core_runs_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/scripts/layers-apart.mjs", "app/scripts/layers-apart.test.mjs"],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_the_count_of_core_layers_runs_with_the_rust_format_alone(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/scripts/core-layers.mjs", "app/scripts/core-layers.test.mjs"],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["rust_fmt"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["window"])

    def test_the_flags_file_runs_rust_and_the_window(self) -> None:
        scope, unclassified = ci_scope.classify(["features.toml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["rust"])

    def test_the_plugins_folder_runs_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["core-plugins/biome.json", "core-plugins/notes/src/a.ts"], "pull_request"
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_what_a_plugin_ships_runs_rust_too(self) -> None:
        for path in (
            "core-plugins/brainsty/manifest.json",
            "core-plugins/brainsty/guide.md",
            "core-plugins/brainsty/package/view.js",
            "core-plugins/brainsty/seal.json",
        ):
            scope, unclassified = ci_scope.classify([path], "pull_request")
            self.assertEqual(unclassified, [], path)
            self.assertTrue(scope["window"], path)
            self.assertTrue(scope["rust"], path)
            self.assertTrue(scope["rust_os"], path)

    def test_the_kit_a_plugin_of_tisty_carries_runs_the_template_that_holds_it_and_no_rust(self) -> None:
        scope, unclassified = ci_scope.classify(["core-plugins/diary/sdk/bridge.ts"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["template"])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_a_plugin_s_code_and_build_run_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "core-plugins/brainsty/src/index.ts",
                "core-plugins/brainsty/build.mjs",
                "core-plugins/brainsty/package.json",
                "core-plugins/brainsty/package-lock.json",
                "core-plugins/brainsty/tsconfig.json",
                "app/scripts/plugin-deps.mjs",
                "app/scripts/plugin-deps.test.mjs",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_a_file_loose_in_plugins_runs_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(["core-plugins/biome.json"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_the_public_api_types_run_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(["packages/tisty-api/src/index.ts"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_the_plugins_apart_check_runs_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["app/scripts/plugins-apart.mjs", "app/scripts/plugins-apart.test.mjs"],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])

    def test_the_agents_parity_list_runs_the_window_and_the_crates(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "app/scripts/agents-parity.json",
                "app/scripts/agents-parity.mjs",
                "app/scripts/agents-parity.test.mjs",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["rust"])

    def test_phone_window_runs_the_window_without_rust(self) -> None:
        scope, unclassified = ci_scope.classify(
            [
                "app/mobile/index.html",
                "app/mobile/main.tsx",
                "app/mobile/vite.config.ts",
                "app/mobile/src/App.tsx",
                "app/mobile/src/tests/today.test.tsx",
            ],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["window"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["rust_fmt"])

    def test_npm_lockfile_runs_engines_native_notices_and_installer_on_pr(self) -> None:
        scope, unclassified = ci_scope.classify(["pnpm-lock.yaml", "pnpm-workspace.yaml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["deps_npm"])
        self.assertTrue(scope["notices"])
        self.assertTrue(scope["window"])
        self.assertTrue(scope["engines"])
        self.assertTrue(scope["markdown"])
        self.assertTrue(scope["window_native"])
        self.assertTrue(scope["installer"])
        self.assertFalse(scope["rust"])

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

    def test_pure_js_logic_runs_window_native_and_installer_on_every_event(self) -> None:
        for event in ("pull_request", "push"):
            scope, unclassified = ci_scope.classify(["app/src/state.ts"], event)
            self.assertEqual(unclassified, [])
            self.assertTrue(scope["window"], event)
            self.assertTrue(scope["engines"], event)
            self.assertTrue(scope["window_native"], event)
            self.assertTrue(scope["installer"], event)

    def test_non_ci_workflow_only_sets_workflows(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/release.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["workflows"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["window"])

    def test_issue_first_workflow_only_sets_workflows(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/issue-first.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["workflows"])
        self.assertFalse(scope["rust"])
        self.assertFalse(scope["window"])

    def test_outside_sonar_workflow_only_sets_workflows(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/outside-sonar.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["workflows"])
        self.assertFalse(scope["rust"])

    def test_android_workflow_only_sets_workflows(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/android.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["workflows"])
        self.assertFalse(scope["rust"])

    def test_ci_workflow_escalates_all(self) -> None:
        scope, unclassified = ci_scope.classify([".github/workflows/ci.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertEqual(scope, ci_scope.full_scope())

    def test_gradle_action_escalates_all_as_the_other_build_actions_do(self) -> None:
        scope, unclassified = ci_scope.classify([".github/actions/gradle/action.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertEqual(scope, ci_scope.full_scope())

    def test_browsers_action_escalates_all_as_the_other_build_actions_do(self) -> None:
        scope, unclassified = ci_scope.classify([".github/actions/browsers/action.yml"], "pull_request")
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

    def test_what_the_plugin_template_is_made_of_runs_its_check(self) -> None:
        for path in (
            "scripts/feed-plugin-keys.mjs",
            "crates/tisty-carrier/src/cloud/policy.rs",
            "templates/plugin/manifest.json",
            "scripts/plugin-contract.mjs",
            "scripts/contract-apart.mjs",
            "scripts/fixtures/openrpc/openrpc-1.3.json",
            "locales/es/app/plugins.json",
            "Cargo.toml",
            "crates/tisty-session/Cargo.toml",
            "app/src-tauri/Cargo.toml",
            "scripts/check-plugin.mjs",
            "scripts/plugin-kit.mjs",
            "scripts/plugin-away.mjs",
            "scripts/plugin-create.test.mjs",
            "templates/create/create.mjs",
            "scripts/community.mjs",
            "crates/tisty-plugin/src/bridge.rs",
            "packages/tisty-api/types.d.ts",
            "app/scripts/plugin-deps.mjs",
        ):
            scope, unclassified = ci_scope.classify([path], "pull_request")
            self.assertEqual(unclassified, [], path)
            self.assertTrue(scope["template"], path)

    def test_the_diary_runs_the_template_that_starts_plugins_from_it_and_its_built_package_does_not(self) -> None:
        for path, runs in (
            ("core-plugins/diary/manifest.json", True),
            ("core-plugins/diary/src/sheet.ts", True),
            ("core-plugins/diary/package/sheet.js", False),
            ("core-plugins/ideas/src/index.ts", False),
        ):
            scope, _ = ci_scope.classify([path], "pull_request")
            self.assertEqual(scope["template"], runs, path)

    def test_a_change_to_the_template_alone_runs_nothing_else(self) -> None:
        scope, unclassified = ci_scope.classify(["templates/plugin/src/index.ts"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertEqual(
            [flag for flag in ci_scope.FLAGS if scope[flag]],
            ["template"],
        )

    def test_what_the_template_checks_with_runs_the_window_too(self) -> None:
        scope, unclassified = ci_scope.classify(["templates/plugin/sdk/deps.mjs"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["template"])
        self.assertTrue(scope["window"])

    def test_the_workflow_the_template_ships_is_checked_as_a_workflow_too(self) -> None:
        scope, unclassified = ci_scope.classify(["templates/plugin/.github/workflows/check.yml"], "pull_request")
        self.assertEqual(unclassified, [])
        self.assertTrue(scope["template"])
        self.assertTrue(scope["workflows"])
        other, _ = ci_scope.classify(["templates/plugin/manifest.json"], "pull_request")
        self.assertFalse(other["workflows"])

    def test_a_proposed_plugin_is_only_data_and_runs_nothing(self) -> None:
        scope, unclassified = ci_scope.classify(
            ["community-plugins/ana/chess-board/manifest.json", "community-plugins/ana/chess-board/source.json"],
            "pull_request",
        )
        self.assertEqual(unclassified, [])
        self.assertEqual([flag for flag in ci_scope.FLAGS if scope[flag]], [])

    def test_anything_else_beside_a_proposed_plugin_runs_everything(self) -> None:
        _, unclassified = ci_scope.classify(["community-plugins/ana/chess-board/build.mjs"], "pull_request")
        self.assertEqual(unclassified, ["community-plugins/ana/chess-board/build.mjs"])

    def test_an_unrelated_path_does_not_run_the_template_check(self) -> None:
        scope, _ = ci_scope.classify(["app/src/marking.tsx"], "pull_request")
        self.assertFalse(scope["template"])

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
