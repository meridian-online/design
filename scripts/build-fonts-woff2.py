#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = [
#   "fonttools==4.69.1",
#   "brotli==1.2.1",
# ]
# ///
"""Emit lossless WOFF2 copies beside every bundled TTF in meridian-design/fonts/.

Each `.woff2` is repacked directly from the upstream `.ttf` beside it using
fontTools + Brotli (`recalcTimestamp=False` for byte-identical output), keeping
every glyph, metric, and OpenType table (`tnum`, `zero`, `calt`) intact.

Usage:
    uv run scripts/build-fonts-woff2.py          # write/update *.woff2
    uv run scripts/build-fonts-woff2.py --check  # verify byte-for-byte + parity
"""

from __future__ import annotations

import argparse
import io
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
FONTS_DIR = ROOT / "meridian-design" / "fonts"


def _feature_tags(font: TTFont, table_tag: str) -> list[str]:
    if table_tag not in font:
        return []
    feature_list = font[table_tag].table.FeatureList
    if feature_list is None:
        return []
    return sorted({rec.FeatureTag for rec in feature_list.FeatureRecord})


def _encode_woff2(ttf_path: Path) -> bytes:
    buf = io.BytesIO()
    with TTFont(ttf_path, recalcTimestamp=False) as font:
        font.flavor = "woff2"
        font.save(buf)
    return buf.getvalue()


def _verify_round_trip(ttf_path: Path, woff2_bytes: bytes) -> None:
    with (
        TTFont(ttf_path, recalcTimestamp=False) as orig,
        TTFont(io.BytesIO(woff2_bytes), recalcTimestamp=False) as rt,
    ):
        orig_tables = set(orig.keys())
        rt_tables = set(rt.keys())
        if orig_tables != rt_tables:
            raise AssertionError(
                f"{ttf_path.name}: table set changed across WOFF2 round-trip: "
                f"missing={sorted(orig_tables - rt_tables)}, "
                f"extra={sorted(rt_tables - orig_tables)}"
            )
        if orig.getGlyphOrder() != rt.getGlyphOrder():
            raise AssertionError(
                f"{ttf_path.name}: glyph order changed across WOFF2 round-trip"
            )
        for tag in ("GSUB", "GPOS"):
            if _feature_tags(orig, tag) != _feature_tags(rt, tag):
                raise AssertionError(
                    f"{ttf_path.name}: {tag} feature tags changed across WOFF2 round-trip"
                )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Emit or verify WOFF2 copies beside meridian-design/fonts/*.ttf."
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify committed WOFF2 files match the TTFs without writing.",
    )
    args = parser.parse_args(argv)

    ttfs = sorted(FONTS_DIR.glob("*.ttf"))
    if not ttfs:
        print(f"build-fonts-woff2: no .ttf files found in {FONTS_DIR}", file=sys.stderr)
        return 1

    expected_stems = {p.stem for p in ttfs}
    actual_woff2s = sorted(FONTS_DIR.glob("*.woff2"))
    orphans = [p.name for p in actual_woff2s if p.stem not in expected_stems]
    if orphans:
        print(
            f"build-fonts-woff2: WOFF2 files with no matching TTF: {', '.join(orphans)}",
            file=sys.stderr,
        )
        return 1

    mismatches: list[str] = []
    total_ttf = 0
    total_woff2 = 0

    for ttf_path in ttfs:
        woff2_path = ttf_path.with_suffix(".woff2")
        woff2_bytes = _encode_woff2(ttf_path)
        _verify_round_trip(ttf_path, woff2_bytes)

        ttf_size = ttf_path.stat().st_size
        woff2_size = len(woff2_bytes)
        total_ttf += ttf_size
        total_woff2 += woff2_size

        if args.check:
            if not woff2_path.is_file():
                mismatches.append(f"{woff2_path.name} (missing)")
            elif woff2_path.read_bytes() != woff2_bytes:
                mismatches.append(f"{woff2_path.name} (bytes differ)")
        else:
            woff2_path.write_bytes(woff2_bytes)
            print(
                f"  {woff2_path.name:30s} {ttf_size:7,d} -> {woff2_size:7,d} "
                f"({woff2_size / ttf_size * 100:4.1f}%)"
            )

    if mismatches:
        print(
            "build-fonts-woff2: out of sync with bundled TTFs:\n  "
            + "\n  ".join(mismatches),
            file=sys.stderr,
        )
        return 1

    mode = "verified" if args.check else "wrote"
    print(
        f"build-fonts-woff2: {mode} {len(ttfs)} files "
        f"({total_ttf:,d} -> {total_woff2:,d} bytes, {total_woff2 / total_ttf * 100:.1f}%)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
