"""Render the documentation gallery from the native renderer's fixtures."""

import json
from pathlib import Path
import re
from urllib.parse import urlsplit
import xml.etree.ElementTree as ET

import owl_uml_class_diagram as owl

ROOT = Path(__file__).resolve().parents[1]
CRATES = ROOT / "crates"
GALLERY = ROOT / "docs/gallery"
SVG = "{http://www.w3.org/2000/svg}"

ET.register_namespace("", SVG[1:-1])


def save_inline_svg(source, output):
    root = ET.fromstring(source)
    stylesheet = root.find(SVG + "style")
    if stylesheet is None or stylesheet.text is None:
        raise ValueError(f"{output}: expected the native adaptive stylesheet")

    colors = {}
    for role, color in re.findall(r"--ouc-([\w-]+):(#[0-9a-f]{6})", stylesheet.text):
        colors.setdefault(role, []).append(color)
    root.remove(stylesheet)
    del root.attrib["font-family"]
    ids = {node.get("id") for node in root.iter()}

    for node in root.iter():
        paints = []
        for token in node.get("class", "").split():
            kind, _, role = token.partition("-")
            if kind in {"f", "s"}:
                light, dark = colors[role]
                attribute = {"f": "fill", "s": "stroke"}[kind]
                paints.append(f"{attribute}:light-dark({light},{dark})")
        if paints:
            node.set("style", ";".join(paints))

        if node.tag == SVG + "a":
            target = node.attrib["href"]
            address = urlsplit(target)
            if target.startswith("#") and address.fragment in ids:
                continue
            if address.scheme == "https" and address.hostname and address.username is None:
                continue
            # Fixture-only anchors and non-HTTPS ontology IRIs remain visible as
            # labels but cannot be projected by GraphArch as website links.
            node.tag = SVG + "g"
            del node.attrib["href"]

    output.write_text(ET.tostring(root, encoding="unicode") + "\n", encoding="utf-8")


def main():
    golden = CRATES / "owl-uml-class-diagram-svg/tests/golden"
    for name in ("person", "knows", "order", "vehicle", "rich"):
        svg = (golden / f"{name}-adaptive.svg").read_text(encoding="utf-8")
        save_inline_svg(svg, GALLERY / f"{name}.svg")

    fixtures = CRATES / "owl-uml-class-diagram/tests/gallery"
    for name in ("dprod", "ekgf", "fibo-be"):
        directory = fixtures / name
        triples = (directory / "input.nt").read_text(encoding="utf-8")
        namespaces = json.loads((directory / "prefixes.json").read_text(encoding="utf-8"))
        prefixes = {prefix: namespace for namespace, prefix in namespaces.items()}
        for fixture in sorted(directory.glob("*.json")):
            if fixture.name == "prefixes.json":
                continue
            focus = json.loads(fixture.read_text(encoding="utf-8"))["focus"]
            diagram = owl.neighborhood(triples, focus, prefixes=prefixes)
            save_inline_svg(owl.render_svg(diagram), GALLERY / name / f"{fixture.stem}.svg")


if __name__ == "__main__":
    main()
