#!/usr/bin/env python3
"""Renew and verify hoarfrost documentation screenshots in doc/img/.

Runs `hoarfrost-gallery` into a staging directory (default: target/gallery-png),
validates manifest.txt, diffs the rendered PNGs against doc/img/, copies only
rendered PNGs (never manifest.txt), and audits README.md image references.

Uses Python 3 standard library only so it runs without extra packages.
"""

from __future__ import annotations

import argparse
import collections
import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import NamedTuple

DEFAULT_STAGING_DIR = Path("target") / "gallery-png"
DEFAULT_DEST_DIR = Path("doc") / "img"
DEFAULT_README = Path("README.md")
MANIFEST_FILE_NAME = "manifest.txt"
STATUS_RENDERED = "rendered"
README_IMAGE_RE = re.compile(r"doc/img/([^\s)\"']+\.png)")

EXIT_OK = 0
EXIT_FAILED = 1
EXIT_USAGE = 2


class ManifestEntry(NamedTuple):
    """One parsed row from hoarfrost-gallery's manifest.txt."""

    status: str
    section: str
    file: str
    pixels: str
    detail: str


class DiffReport(NamedTuple):
    """Comparison between staged PNGs and destination doc/img/ PNGs."""

    added: list[str]
    removed: list[str]
    changed: list[tuple[str, int, int]]
    unchanged: list[str]


class ReadmeAudit(NamedTuple):
    """Audit result comparing README.md image links against doc/img/*.png."""

    referenced_count: int
    on_disk_count: int
    duplicates: list[str]
    missing: list[str]
    unreferenced: list[str]

    @property
    def is_clean(self) -> bool:
        return not (self.duplicates or self.missing or self.unreferenced)


def find_repo_root(start: Path) -> Path:
    """Walk upward from `start` until the hoarfrost workspace root is found."""
    resolved = start.resolve()
    candidates = [resolved] if resolved.is_dir() else [resolved.parent]
    candidates.extend(candidates[0].parents)
    for directory in candidates:
        if (directory / "Cargo.toml").is_file() and (
            directory / "src" / "hoarfrost-gallery"
        ).is_dir():
            return directory
    raise FileNotFoundError(
        f"Could not locate hoarfrost workspace root from {resolved}"
    )


def find_cargo(explicit: str | None) -> str:
    """Locate the cargo executable via --cargo, PATH, or ~/.cargo/bin."""
    if explicit:
        return explicit

    found = shutil.which("cargo")
    if found:
        return found

    binary = "cargo.exe" if os.name == "nt" else "cargo"
    fallback = Path.home() / ".cargo" / "bin" / binary
    if fallback.is_file():
        return str(fallback)

    raise FileNotFoundError(
        "Could not find `cargo` on PATH or in ~/.cargo/bin; pass --cargo <path>."
    )


def parse_manifest(manifest_path: Path) -> list[ManifestEntry]:
    """Parse tab-separated manifest rows, ignoring comments and blank lines."""
    if not manifest_path.is_file():
        raise FileNotFoundError(f"Manifest not found: {manifest_path}")

    entries: list[ManifestEntry] = []
    for line_no, raw in enumerate(
        manifest_path.read_text(encoding="utf-8").splitlines(), start=1
    ):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = raw.split("\t")
        if len(parts) != 5:
            raise ValueError(
                f"Malformed manifest row at {manifest_path}:{line_no}: "
                f"expected 5 tab-separated columns, got {len(parts)}"
            )
        entries.append(ManifestEntry(*parts))
    return entries


def sha256_file(path: Path) -> str:
    """Compute the SHA-256 hex digest of a file."""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while chunk := handle.read(65536):
            digest.update(chunk)
    return digest.hexdigest()


def run_gallery(
    cargo: str,
    repo_root: Path,
    staging_dir: Path,
    width: float | None,
    scale: float | None,
    filter_fragment: str | None,
) -> int:
    """Invoke `cargo run -p hoarfrost-gallery` into `staging_dir`."""
    cmd = [
        cargo,
        "run",
        "-p",
        "hoarfrost-gallery",
        "--",
        "--out",
        str(staging_dir),
    ]
    if width is not None:
        cmd.extend(["--width", f"{width:g}"])
    if scale is not None:
        cmd.extend(["--scale", f"{scale:g}"])
    if filter_fragment is not None:
        cmd.extend(["--filter", filter_fragment])

    print(f"Running: {' '.join(cmd)}")
    completed = subprocess.run(cmd, cwd=repo_root, check=False)
    return completed.returncode


def compare_pngs(
    staging_dir: Path,
    dest_dir: Path,
    staged_files: list[str],
    is_filtered: bool,
) -> DiffReport:
    """Compare staged PNGs listed in manifest.txt against existing doc/img/ PNGs."""
    staged_set = set(staged_files)
    dest_files = (
        sorted(path.name for path in dest_dir.glob("*.png"))
        if dest_dir.is_dir()
        else []
    )
    dest_set = set(dest_files)

    added = sorted(staged_set - dest_set)
    removed = [] if is_filtered else sorted(dest_set - staged_set)
    changed: list[tuple[str, int, int]] = []
    unchanged: list[str] = []

    for name in sorted(staged_set & dest_set):
        staged_path = staging_dir / name
        dest_path = dest_dir / name
        if sha256_file(staged_path) != sha256_file(dest_path):
            changed.append((name, dest_path.stat().st_size, staged_path.stat().st_size))
        else:
            unchanged.append(name)

    return DiffReport(
        added=added,
        removed=removed,
        changed=changed,
        unchanged=unchanged,
    )


def apply_updates(
    staging_dir: Path,
    dest_dir: Path,
    staged_files: list[str],
    removed: list[str],
    prune: bool,
) -> None:
    """Copy staged PNGs into `dest_dir` and optionally prune removed PNGs."""
    dest_dir.mkdir(parents=True, exist_ok=True)
    for name in staged_files:
        shutil.copy2(staging_dir / name, dest_dir / name)

    if prune:
        for name in removed:
            target = dest_dir / name
            if target.is_file():
                target.unlink()


def audit_readme(readme_path: Path, png_names: set[str]) -> ReadmeAudit:
    """Verify README.md doc/img/*.png links match `png_names` 1:1."""
    if not readme_path.is_file():
        raise FileNotFoundError(f"README not found: {readme_path}")

    text = readme_path.read_text(encoding="utf-8")
    matches = README_IMAGE_RE.findall(text)
    counts = collections.Counter(matches)
    duplicates = sorted(name for name, count in counts.items() if count > 1)
    referenced_set = set(matches)

    missing = sorted(referenced_set - png_names)
    unreferenced = sorted(png_names - referenced_set)

    return ReadmeAudit(
        referenced_count=len(matches),
        on_disk_count=len(png_names),
        duplicates=duplicates,
        missing=missing,
        unreferenced=unreferenced,
    )


def print_diff_report(report: DiffReport) -> None:
    """Print a concise summary of added, removed, changed, and unchanged PNGs."""
    print(
        f"Diff summary: {len(report.added)} added, {len(report.removed)} removed, "
        f"{len(report.changed)} changed, {len(report.unchanged)} unchanged"
    )
    if report.added:
        print("  Added:")
        for name in report.added:
            print(f"    + {name}")
    if report.removed:
        print("  Removed (not produced by sweep):")
        for name in report.removed:
            print(f"    - {name}")
    if report.changed:
        print("  Changed:")
        for name, old_size, new_size in report.changed:
            print(f"    ~ {name} ({old_size} -> {new_size} bytes)")


def print_readme_audit(audit: ReadmeAudit, projected: bool) -> None:
    """Print README.md link audit results."""
    scope = "projected doc/img" if projected else "doc/img"
    print(
        f"README audit ({scope}): {audit.referenced_count} referenced, "
        f"{audit.on_disk_count} on disk, {len(audit.duplicates)} duplicates, "
        f"{len(audit.missing)} missing, {len(audit.unreferenced)} unreferenced"
    )
    if audit.duplicates:
        print(f"  Duplicate references: {', '.join(audit.duplicates)}")
    if audit.missing:
        print(f"  Missing from doc/img: {', '.join(audit.missing)}")
    if audit.unreferenced:
        print(f"  Unreferenced in README.md: {', '.join(audit.unreferenced)}")


def resolve_under(repo_root: Path, path: Path) -> Path:
    """Resolve `path` relative to `repo_root` when not absolute."""
    return path if path.is_absolute() else (repo_root / path)


def build_parser() -> argparse.ArgumentParser:
    """Build the CLI argument parser."""
    parser = argparse.ArgumentParser(
        description=(
            "Regenerate hoarfrost widget screenshots with hoarfrost-gallery, "
            "copy PNGs into doc/img/, and audit README.md references."
        )
    )
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=None,
        help="Path to the hoarfrost repository root (auto-detected by default).",
    )
    parser.add_argument(
        "--cargo",
        type=str,
        default=None,
        help="Explicit path to the cargo executable.",
    )
    parser.add_argument(
        "--staging-dir",
        type=Path,
        default=DEFAULT_STAGING_DIR,
        help=f"Staging output directory for hoarfrost-gallery (default: {DEFAULT_STAGING_DIR}).",
    )
    parser.add_argument(
        "--dest-dir",
        type=Path,
        default=DEFAULT_DEST_DIR,
        help=f"Destination directory for committed PNGs (default: {DEFAULT_DEST_DIR}).",
    )
    parser.add_argument(
        "--readme",
        type=Path,
        default=DEFAULT_README,
        help=f"README file to audit for doc/img links (default: {DEFAULT_README}).",
    )
    parser.add_argument(
        "--width",
        type=float,
        default=None,
        help="Optional card width in logical pixels forwarded to hoarfrost-gallery.",
    )
    parser.add_argument(
        "--scale",
        type=float,
        default=None,
        help="Optional raster scale forwarded to hoarfrost-gallery.",
    )
    parser.add_argument(
        "--filter",
        dest="filter_fragment",
        type=str,
        default=None,
        help="Optional section id substring filter forwarded to hoarfrost-gallery.",
    )
    parser.add_argument(
        "--skip-render",
        action="store_true",
        help="Skip invoking hoarfrost-gallery and reuse existing files in --staging-dir.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Render and print diff/audit reports without modifying --dest-dir.",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help=(
            "Do not modify --dest-dir; exit non-zero if any PNG differs from "
            "the sweep or if README.md is out of sync."
        ),
    )
    parser.add_argument(
        "--prune",
        action="store_true",
        help="Delete PNGs in --dest-dir not produced by a full (unfiltered) sweep.",
    )
    parser.add_argument(
        "--no-readme-check",
        action="store_true",
        help="Skip auditing README.md doc/img/*.png references.",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    """CLI entry point."""
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.prune and args.filter_fragment:
        print("error: --prune cannot be combined with --filter", file=sys.stderr)
        return EXIT_USAGE

    try:
        repo_root = (
            args.repo_root.resolve()
            if args.repo_root is not None
            else find_repo_root(Path(__file__))
        )
    except FileNotFoundError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return EXIT_USAGE

    staging_dir = resolve_under(repo_root, args.staging_dir)
    dest_dir = resolve_under(repo_root, args.dest_dir)
    readme_path = resolve_under(repo_root, args.readme)

    if not args.skip_render:
        try:
            cargo = find_cargo(args.cargo)
        except FileNotFoundError as exc:
            print(f"error: {exc}", file=sys.stderr)
            return EXIT_USAGE

        exit_code = run_gallery(
            cargo=cargo,
            repo_root=repo_root,
            staging_dir=staging_dir,
            width=args.width,
            scale=args.scale,
            filter_fragment=args.filter_fragment,
        )
        if exit_code != 0:
            print(
                f"error: hoarfrost-gallery exited with code {exit_code}",
                file=sys.stderr,
            )
            return EXIT_FAILED

    manifest_path = staging_dir / MANIFEST_FILE_NAME
    try:
        entries = parse_manifest(manifest_path)
    except (FileNotFoundError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return EXIT_FAILED

    if not entries:
        print("error: manifest contains no rendered entries", file=sys.stderr)
        return EXIT_FAILED

    failed_entries = [entry for entry in entries if entry.status != STATUS_RENDERED]
    if failed_entries:
        print(
            f"error: {len(failed_entries)} section(s) failed to render:",
            file=sys.stderr,
        )
        for entry in failed_entries:
            print(f"  - {entry.section}: {entry.detail}", file=sys.stderr)
        return EXIT_FAILED

    staged_files = [entry.file for entry in entries]
    missing_staged = [
        name for name in staged_files if not (staging_dir / name).is_file()
    ]
    if missing_staged:
        print(
            f"error: manifest lists PNG(s) missing from {staging_dir}: "
            f"{', '.join(missing_staged)}",
            file=sys.stderr,
        )
        return EXIT_FAILED

    is_filtered = args.filter_fragment is not None
    report = compare_pngs(staging_dir, dest_dir, staged_files, is_filtered=is_filtered)
    print_diff_report(report)

    write_enabled = not args.dry_run and not args.check
    if write_enabled:
        apply_updates(
            staging_dir=staging_dir,
            dest_dir=dest_dir,
            staged_files=staged_files,
            removed=report.removed,
            prune=args.prune,
        )
        action = "Copied" if not args.prune else "Synced"
        print(f"{action} {len(staged_files)} PNG(s) into {dest_dir}")

    readme_failed = False
    if not args.no_readme_check:
        if args.dry_run and not args.check:
            existing = (
                {path.name for path in dest_dir.glob("*.png")}
                if dest_dir.is_dir()
                else set()
            )
            disk_names = existing | set(staged_files)
            if args.prune:
                disk_names -= set(report.removed)
            projected = True
        else:
            disk_names = (
                {path.name for path in dest_dir.glob("*.png")}
                if dest_dir.is_dir()
                else set()
            )
            projected = False

        try:
            audit = audit_readme(readme_path, disk_names)
        except FileNotFoundError as exc:
            print(f"error: {exc}", file=sys.stderr)
            return EXIT_FAILED

        print_readme_audit(audit, projected=projected)
        readme_failed = not audit.is_clean

    if args.check and (report.added or report.removed or report.changed):
        print("error: screenshots in doc/img are out of date", file=sys.stderr)
        return EXIT_FAILED

    if readme_failed:
        print("error: README.md screenshot references are out of sync", file=sys.stderr)
        return EXIT_FAILED

    return EXIT_OK


if __name__ == "__main__":
    raise SystemExit(main())
