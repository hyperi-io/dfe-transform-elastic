#!/usr/bin/env python3
# SPDX-License-Identifier: BUSL-1.1
# Copyright (c) 2026 HYPERI PTY LIMITED
"""Tests for the variant export in emit_variants.py, which dfe-schemas checks its catalogue against."""

import sys
import unittest
from pathlib import Path

import yaml

sys.path.insert(0, str(Path(__file__).resolve().parent))

import emit_variants
import sources


def _source(
    *, intakes: tuple[str, ...], name: str, transforms: tuple[str, ...]
) -> sources.Source:
    """A declared source carrying only what the export reads."""
    return sources.Source(
        data_stream="log",
        fixture_dir=f"{name}/log",
        framing=None,
        intakes=intakes,
        name=name,
        package=name,
        pipelines=f"{name}/log",
        transforms=transforms,
    )


class Render(unittest.TestCase):
    """The export's order, format and coverage of the declaration."""

    def test_every_variant_sorted_takes_every_intake(self) -> None:
        declared = {
            "zeta": _source(
                intakes=("fetcher", "beats"), name="zeta", transforms=("default",)
            ),
            "acme": _source(
                intakes=("receiver", "beats"),
                name="acme",
                transforms=("json", "default"),
            ),
        }
        laid_out = {"filebeat.mac.default": ("hyperi_agent", "edge_integration_macos")}
        body = emit_variants.render(declared=declared, laid_out=laid_out)
        self.assertEqual(
            body.removeprefix(emit_variants.HEADER),
            "filebeat.acme.default: [beats, fetcher, receiver]\n"
            "filebeat.acme.json: [beats, fetcher, receiver]\n"
            "filebeat.mac.default: [beats, edge_integration_macos, fetcher, hyperi_agent, receiver]\n"
            "filebeat.zeta.default: [beats, fetcher, receiver]\n",
        )

    def test_the_declaration_exports_every_registry_name_with_its_intakes(self) -> None:
        wrappers = {"beats", "fetcher", "receiver"}
        expected = {name: sorted(wrappers.union(intakes)) for name, intakes in sources.LAID_OUT.items()}
        self.assertIn("filebeat.macos_audit.default", expected)
        for source in sources.SOURCES.values():
            for name in source.registry_names:
                expected[name] = sorted(wrappers.union(source.intakes))
        self.assertEqual(yaml.safe_load(self._rendered()), expected)

    def test_the_declaration_renders_the_same_twice(self) -> None:
        self.assertEqual(self._rendered(), self._rendered())

    def _rendered(self) -> str:
        return emit_variants.render(declared=sources.SOURCES, laid_out=sources.LAID_OUT)


if __name__ == "__main__":
    unittest.main()
