#!/usr/bin/env python3
"""Classify changed paths into CI domains with conservative escalation."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

FLAGS = (
    "rust",
    "rust_fmt",
    "rust_os",
    "news_data",
    "locales_data",
    "window",
    "engines",
    "window_native",
    "pace",
    "installer",
    "guide_static",
    "guide_journey",
    "markdown",
    "deps_rust",
    "deps_npm",
    "workflows",
    "notices",
)

NON_CI_WORKFLOWS = re.compile(
    r"^\.github/workflows/("
    r"advisories|android|caches|cla|cla-recheck|codeql|commits|contracts|contributors|"
    r"feed|fuzz|guide|locales|mentions|mutants-sweep|outside-ci|posts|"
    r"release|rules|stryker-dry-run|versions|warm-release-cache"
    r")\.yml$"
)

LOW_IMPACT_EXACT = {
    ".editorconfig",
    ".gitattributes",
    ".gitignore",
    ".github/FUNDING.yml",
    ".github/dependabot.yml",
    ".github/earlier-releases.json",
    ".github/labeler.yml",
    ".github/not-this-spanish.txt",
    ".github/oversized.txt",
    ".github/pull_request_template.md",
    ".github/system-cfg.txt",
    ".cargo/mutants.toml",
    "LICENSE",
    "NOTICE",
    "app/.gitignore",
    "app/stryker.config.json",
    "app/vite.mutants.config.ts",
    "docs/posts.json",
    "docs/read-against",
    "glama.json",
    "server.json",
}

LOW_IMPACT_PREFIXES = (
    ".github/ISSUE_TEMPLATE/",
    ".github/codeql/",
    ".github/winget/",
    "assets/hero/",
    "assets/mascot/",
    "assets/screens/",
    "hooks/",
)

RUST_OS_CRATES = (
    "crates/tisty-core/",
    "crates/tisty-cli/",
    "crates/tisty-sync/",
    "crates/tisty-carrier/",
    "crates/tisty-platform/",
    "crates/tisty-session/",
)

RUST_ISOLATED_CRATES = (
    "crates/tisty-nl/",
    "crates/tisty-google/",
    "crates/tisty-onedrive/",
    "crates/tisty-webdav/",
    "crates/tisty-flags/",
    "crates/tisty-locales/",
    "crates/tisty-plugin/",
    "crates/tisty-sign-plugin/",
)

PACE_CRATES = ("crates/tisty-gauge/",)

RUST_SHARING_CRATES = (
    "crates/tisty-sharing/",
    "crates/tisty-envelope/",
    "crates/tisty-share-proto/",
)

RUST_GUIDE_CRATES = (
    "crates/tisty-help/",
    "crates/tisty-sign-guide/",
)

WINDOW_NATIVE_PREFIXES = (
    "app/public/",
    "packages/tisty-editor/",
    "packages/tisty-sheet/",
    "packages/tisty-platform/",
)

CI_CORE_FILES = {
    ".github/workflows/ci.yml",
    "scripts/ci_scope.py",
    "scripts/ci_scope_test.py",
}

CI_CORE_ACTION_PREFIXES = (
    ".github/actions/dev-drive/",
    ".github/actions/prepare/",
    ".github/actions/sidecar/",
    ".github/actions/toolchain/",
)

ZERO_SHA = "0" * 40


def empty_scope() -> dict[str, bool]:
    return {flag: False for flag in FLAGS}


def full_scope() -> dict[str, bool]:
    return {flag: True for flag in FLAGS}


def _enable_all(scope: dict[str, bool]) -> None:
    for flag in FLAGS:
        scope[flag] = True


def _mark(scope: dict[str, bool], *flags: str) -> None:
    for flag in flags:
        scope[flag] = True


def _classify_path(path: str, scope: dict[str, bool]) -> bool:
    """Return True if path matched a known rule; False triggers conservative escalation."""
    if path in CI_CORE_FILES or path.startswith(CI_CORE_ACTION_PREFIXES):
        _enable_all(scope)
        return True

    if path.startswith((".github/actions/tested/", ".github/scripts/")):
        _mark(scope, "workflows")
        return True

    if NON_CI_WORKFLOWS.match(path):
        _mark(scope, "workflows")
        return True

    if path.startswith("app/src-tauri/resources/guide/"):
        _mark(scope, "guide_static")
        if path.endswith(".md"):
            _mark(scope, "markdown")
        return True

    if path == "app/src/news.json":
        _mark(scope, "news_data")
        return True

    if path == "scripts/news.sh":
        _mark(scope, "news_data", "workflows")
        return True

    if path in ("THIRD-PARTY-BUNDLED.md", "THIRD-PARTY-LICENSES.md"):
        _mark(scope, "markdown", "notices")
        return True

    if path == ".markdownlint-cli2.jsonc":
        _mark(scope, "markdown")
        return True

    if path.startswith("docs/help/"):
        _mark(scope, "rust", "rust_fmt", "rust_os", "installer", "guide_journey")
        if path.endswith(".md"):
            _mark(scope, "markdown")
        return True

    if path in LOW_IMPACT_EXACT or path.startswith(LOW_IMPACT_PREFIXES):
        if path.startswith(".github/"):
            _mark(scope, "workflows")
        return True

    if path.startswith("fuzz/"):
        if path.endswith(".rs"):
            _mark(scope, "rust_fmt")
        return True

    if path.startswith("locales/"):
        if path.endswith(".md"):
            _mark(scope, "markdown")
            return True
        # The crates (tisty-locales, tisty-nl, tisty-help) and the window both read these at build time.
        _mark(scope, "rust", "window", "engines", "locales_data", "guide_static")
        return True

    if path in ("Cargo.toml", "Cargo.lock"):
        _mark(
            scope,
            "rust",
            "rust_fmt",
            "rust_os",
            "deps_rust",
            "notices",
            "engines",
            "installer",
            "guide_journey",
        )
        return True

    if path == "deny.toml":
        _mark(scope, "deps_rust")
        return True

    if path == "rustfmt.toml":
        _mark(scope, "rust_fmt")
        return True

    if path == "features.toml":
        _mark(scope, "rust", "rust_fmt", "rust_os", "installer", "guide_journey", "window")
        return True

    if path in (
        "rust-toolchain.toml",
        "clippy.toml",
        ".config/nextest.toml",
        ".cargo/config.toml",
    ):
        _mark(scope, "rust", "rust_fmt", "rust_os", "installer", "guide_journey")
        return True

    if path.startswith("crates/"):
        if path.endswith(".md"):
            _mark(scope, "markdown")
        if path.endswith("/Cargo.toml"):
            _mark(scope, "deps_rust", "notices")
        if path.startswith("crates/tisty-markdown/"):
            _mark(
                scope,
                "rust",
                "rust_fmt",
                "window",
                "engines",
                "window_native",
                "guide_static",
                "guide_journey",
            )
            return True
        if path.startswith(RUST_OS_CRATES):
            _mark(scope, "rust", "rust_fmt", "rust_os")
            if path.startswith(("crates/tisty-cli/", "crates/tisty-platform/")):
                _mark(scope, "installer")
            if path.startswith("crates/tisty-core/"):
                _mark(scope, "guide_journey")
            return True
        if path.startswith(PACE_CRATES):
            _mark(scope, "rust", "rust_fmt", "pace")
            return True
        if path.startswith(RUST_SHARING_CRATES):
            _mark(scope, "rust", "rust_fmt", "guide_journey")
            return True
        if path.startswith(RUST_GUIDE_CRATES):
            _mark(scope, "rust", "rust_fmt", "guide_static", "guide_journey")
            return True
        if path.startswith(RUST_ISOLATED_CRATES):
            _mark(scope, "rust", "rust_fmt")
            return True
        # Unknown new crate: escalate conservatively.
        return False

    # The phone's shell builds for Android and iOS; the APK job and the crate checks on both phones follow it.
    if path.startswith(
        ("app/mobile/src-tauri/", "app/mobile/reminders/", "app/mobile/keystore/", "app/mobile/debug/")
    ):
        if path in (
            "app/mobile/src-tauri/Cargo.toml",
            "app/mobile/reminders/Cargo.toml",
            "app/mobile/keystore/Cargo.toml",
        ):
            _mark(scope, "deps_rust", "notices")
        _mark(scope, "rust", "rust_fmt")
        return True

    # The phone's window is linted, built and tested by the window job, as `npm test` runs it.
    if path.startswith("app/mobile/"):
        _mark(scope, "window")
        return True

    if path.startswith("app/src-tauri/"):
        if path == "app/src-tauri/Cargo.toml":
            _mark(scope, "deps_rust", "notices")
        _mark(
            scope,
            "rust",
            "rust_fmt",
            "rust_os",
            "installer",
            "window",
            "engines",
            "window_native",
            "guide_journey",
        )
        return True

    if path in ("package.json", "package-lock.json", "app/package.json") or (
        path.startswith("packages/") and path.endswith("/package.json")
    ):
        _mark(scope, "deps_npm", "notices", "window", "engines", "guide_static")
        if path in ("package.json", "package-lock.json"):
            _mark(scope, "markdown")
        return True

    if path == "app/index.html" or path.startswith(WINDOW_NATIVE_PREFIXES):
        _mark(scope, "window", "engines", "window_native", "guide_static", "guide_journey")
        return True

    if path.startswith("app/scripts/engines"):
        _mark(scope, "window", "engines", "window_native", "pace")
        return True

    if path in (
        "app/scripts/guide.css",
        "app/scripts/guide.mjs",
        "app/scripts/guide-site.mjs",
        "app/scripts/finished.mjs",
    ):
        _mark(scope, "guide_static")
        return True

    if path in ("app/scripts/chrome.mjs", "app/scripts/finisher.mjs"):
        _mark(scope, "guide_static", "guide_journey")
        return True

    if path == "app/scripts/journey.mjs":
        _mark(scope, "guide_journey")
        return True

    if path.startswith("app/e2e/"):
        _mark(scope, "window")
        return True

    if path in ("app/scripts/core-layers.mjs", "app/scripts/core-layers.test.mjs"):
        _mark(scope, "rust_fmt")
        return True

    if path.startswith("app/scripts/agents-parity."):
        _mark(scope, "window", "rust")
        return True

    if path in (
        "app/scripts/windows-apart.mjs",
        "app/scripts/light-viewer.mjs",
        "app/scripts/layers-apart.mjs",
        "app/scripts/layers-apart.test.mjs",
        "app/scripts/plugins-apart.mjs",
        "app/scripts/plugins-apart.test.mjs",
        "app/scripts/plugin-deps.mjs",
        "app/scripts/plugin-deps.test.mjs",
        "app/scripts/plugins-rebuilt.mjs",
        "app/scripts/plugins-rebuilt.test.mjs",
    ) or path.startswith("plugins/"):
        _mark(scope, "window")
        # The Rust tests read what a plugin ships (manifest, guides, built package, review); its code and build stay the window's.
        shipped = path.split("/")
        if shipped[0] == "plugins" and len(shipped) >= 3 and shipped[2] not in ("src", "build.mjs", "package.json", "package-lock.json", "tsconfig.json"):
            _mark(scope, "rust", "rust_os")
        return True

    if path.startswith(
        ("app/src/", "packages/tisty-diagrams/", "packages/tisty-light-viewer/", "packages/tisty-api/")
    ) or path in (
        "app/biome.json",
        "app/tsconfig.json",
        "app/tsconfig.node.json",
        "app/tsconfig.node.tsbuildinfo",
        "app/vite.config.ts",
    ):
        _mark(scope, "window", "engines", "guide_static", "guide_journey")
        if path.endswith(".css"):
            _mark(scope, "window_native")
        return True

    if path.startswith("contracts/"):
        if path.endswith(".md"):
            _mark(scope, "markdown")
            return True
        _mark(
            scope,
            "rust",
            "rust_fmt",
            "rust_os",
            "window",
            "engines",
            "window_native",
            "guide_static",
            "guide_journey",
        )
        return True

    if path.startswith("fixtures/"):
        _mark(scope, "rust", "rust_os")
        if path.startswith(("fixtures/markdown.json", "fixtures/guide-")):
            _mark(scope, "window", "engines", "guide_static")
        return True

    if path.startswith("assets/icons/"):
        _mark(scope, "installer", "window")
        return True

    if path.startswith("scripts/"):
        _mark(scope, "workflows")
        if path in (
            "scripts/installer-smoke.ps1",
            "scripts/installer-size.mjs",
            "scripts/installer-size.test.mjs",
            "scripts/sidecar.sh",
        ):
            _mark(scope, "installer", "rust_os")
        elif path == "scripts/third-party.mjs" or path.startswith("scripts/licences/"):
            _mark(scope, "notices")
        elif path.startswith(("scripts/locales.", "scripts/translate.")):
            _mark(scope, "locales_data")
        elif path.startswith(("scripts/check", "scripts/promises")):
            _mark(scope, "window")
        return True

    if path.endswith(".md"):
        _mark(scope, "markdown")
        if path.startswith(".github/"):
            _mark(scope, "workflows")
        return True

    return False


def classify(paths: list[str], event: str) -> tuple[dict[str, bool], list[str]]:
    """Classify changed paths for a GitHub event, returning (scope, unclassified)."""
    if event not in ("pull_request", "push") or not paths:
        return full_scope(), []

    scope = empty_scope()
    unclassified: list[str] = []

    for raw in paths:
        path = raw.strip().replace("\\", "/")
        if not path:
            continue
        if not _classify_path(path, scope):
            unclassified.append(path)
            _enable_all(scope)

    # Every crate ends up in tisty-gui, which only builds on Windows and macOS, and the installer
    # packs the window: a change to either is only tested once the app is built and installed.
    if scope["rust"]:
        scope["rust_os"] = True
        scope["installer"] = True
    if scope["engines"]:
        scope["window_native"] = True
    # What a tick, a snapshot and a sync round cost moves with the store's crates and the window alike.
    if scope["rust_os"] or scope["window"]:
        scope["pace"] = True
    if scope["window"]:
        scope["installer"] = True

    return scope, unclassified


def _git_commit_exists(sha: str) -> bool:
    if not sha or sha == ZERO_SHA:
        return False
    res = subprocess.run(
        ["git", "cat-file", "-e", f"{sha}^{{commit}}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    return res.returncode == 0


def _changed_files(event: str, base: str, before: str) -> list[str] | None:
    if event == "pull_request":
        if not _git_commit_exists(base):
            return None
        merge_base = subprocess.run(
            ["git", "merge-base", base, "HEAD"],
            capture_output=True,
            text=True,
        )
        if merge_base.returncode != 0 or not merge_base.stdout.strip():
            return None
        diff_from = merge_base.stdout.strip()
    elif event == "push":
        if not _git_commit_exists(before):
            return None
        diff_from = before
    else:
        return None

    diff = subprocess.run(
        ["git", "diff", "--name-only", "-z", "--no-renames", diff_from, "HEAD"],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if diff.returncode != 0:
        return None
    return [line for line in diff.stdout.split("\0") if line]


def main() -> int:
    event = os.environ.get("EVENT", "")
    base = os.environ.get("BASE", "")
    before = os.environ.get("BEFORE", "")

    paths = _changed_files(event, base, before)
    if paths is None:
        scope, unclassified = full_scope(), []
        reason = f"escalated all domains (event={event or 'unknown'}, base/before unavailable)"
    else:
        scope, unclassified = classify(paths, event)
        if unclassified:
            reason = f"escalated all domains due to unclassified path(s): {', '.join(unclassified[:5])}"
        else:
            enabled = [flag for flag in FLAGS if scope[flag]]
            reason = f"{len(paths)} file(s) -> {', '.join(enabled) or 'none'}"

    print(f"ci_scope: {reason}")
    lines = [f"{flag}={'true' if scope[flag] else 'false'}" for flag in FLAGS]
    output_path = os.environ.get("GITHUB_OUTPUT")
    if output_path:
        with Path(output_path).open("a", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
    else:
        print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main())
