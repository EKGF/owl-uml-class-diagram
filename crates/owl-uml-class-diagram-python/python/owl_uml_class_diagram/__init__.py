"""UML class neighbourhood diagrams from OWL/RDF.

Compute the bounded UML neighbourhood of one OWL class, its UML projection,
native SVG (no Java) and PlantUML source. Rendering arbitrary PlantUML needs
a Java runtime; see :func:`render_plantuml_svg`.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any, Iterable, Mapping, Optional, Tuple, Union

from . import _native
from ._native import JavaUnavailableError, OwlUmlError, PlantUmlError

__all__ = [
    "JavaUnavailableError",
    "OwlUmlError",
    "PlantUmlError",
    "description",
    "neighborhood",
    "projection",
    "render_plantuml_svg",
    "render_svg",
    "to_plantuml",
]

Triple = Tuple[str, str, str]
Triples = Union[str, Iterable[Triple]]


def _term(value: str, position: str) -> str:
    """An N-Triples term: written as is, or a bare IRI wrapped in <>."""
    if not isinstance(value, str) or not value:
        raise OwlUmlError(f"{position} must be a non-empty string")
    if value.startswith(("<", "_:")) or (position == "object" and value.startswith('"')):
        return value
    if any(character in value for character in '<>"{}|^`\\ \n'):
        raise OwlUmlError(f"{position} is not an IRI or N-Triples term: {value!r}")
    return f"<{value}>"


def _text(triples: Triples) -> str:
    if isinstance(triples, str):
        return triples
    lines = []
    for triple in triples:
        if len(triple) != 3:
            raise OwlUmlError("each triple must be a (subject, predicate, object) tuple")
        subject, predicate, value = triple
        lines.append(
            f"{_term(subject, 'subject')} {_term(predicate, 'predicate')} "
            f"{_term(value, 'object')} ."
        )
    return "\n".join(lines) + "\n"


def neighborhood(
    triples: Triples,
    focus_iri: str,
    lang: str = "en",
    fact_limit: Optional[int] = None,
    prefixes: Optional[Mapping[str, str]] = None,
) -> dict[str, Any]:
    """The neighbourhood document of ``focus_iri``.

    ``triples`` is Turtle or N-Triples text, or (subject, predicate, object)
    tuples whose terms are bare IRIs or N-Triples terms (``"text"@en``,
    ``_:b0``). ``prefixes`` maps prefix to namespace IRI for compact labels.
    """
    text = _native.neighborhood(
        _text(triples), focus_iri, lang, fact_limit, dict(prefixes or {})
    )
    return json.loads(text)


def projection(neighborhood: Mapping[str, Any]) -> dict[str, Any]:
    """The UML projection document of a neighbourhood."""
    return json.loads(_native.projection(json.dumps(neighborhood)))


def to_plantuml(neighborhood: Mapping[str, Any]) -> str:
    """PlantUML source of a neighbourhood; node links are
    ``./owl-uml-node/n<index>`` placeholders."""
    return _native.to_plantuml(json.dumps(neighborhood))[0]


def description(neighborhood: Mapping[str, Any]) -> str:
    """The plain-language description of what the diagram draws."""
    return _native.to_plantuml(json.dumps(neighborhood))[1]


def render_svg(neighborhood: Mapping[str, Any], *, fixed_colors: bool = False) -> str:
    """Native SVG of a neighbourhood; no Java is needed.

    By default colours are CSS custom properties with a dark variant;
    ``fixed_colors=True`` writes fixed light colours for PDF embedding.
    """
    return _native.render_svg(json.dumps(neighborhood), fixed_colors)


def _cache() -> Path:
    configured = os.environ.get("OWL_UML_CACHE")
    if configured:
        return Path(configured)
    base = os.environ.get("XDG_CACHE_HOME") or (Path.home() / ".cache")
    return Path(base) / "owl-uml-class-diagram"


def render_plantuml_svg(plantuml_source: str, *, cache_dir: Optional[Union[str, Path]] = None) -> str:
    """SVG of any PlantUML source.

    Needs Java: ``OWL_UML_JAVA_HOME``, ``JAVA_HOME`` or ``java`` on PATH,
    otherwise a Temurin runtime is downloaded into the cache. The pinned
    PlantUML jar is downloaded and verified on first use. Raises
    :class:`JavaUnavailableError` when no Java runtime can be used.
    """
    cache = Path(cache_dir) if cache_dir is not None else _cache()
    return _native.render_plantuml_svg(plantuml_source, str(cache))
