"""The Python package over the native bindings."""

import os

import pytest

import owl_uml_class_diagram as oucd

TURTLE = """
@prefix ex: <https://example.org/> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
ex:Person a owl:Class ; rdfs:label "Person"@en ; rdfs:subClassOf ex:Agent ,
  [ a owl:Restriction ; owl:onProperty ex:knows ;
    owl:minQualifiedCardinality "1"^^xsd:nonNegativeInteger ; owl:onClass ex:Agent ] .
ex:Agent a owl:Class .
ex:knows a owl:ObjectProperty .
ex:name a owl:DatatypeProperty ; rdfs:domain ex:Person ; rdfs:range xsd:string .
"""
FOCUS = "https://example.org/Person"
PREFIXES = {"ex": "https://example.org/"}


def test_neighborhood_from_turtle():
    document = oucd.neighborhood(TURTLE, FOCUS, prefixes=PREFIXES)
    assert document["schema"] == 3
    assert document["diagram"]["focus"]["id"] == FOCUS
    assert document["diagram"]["edges"]


def test_neighborhood_from_tuples():
    triples = [
        (FOCUS, "http://www.w3.org/1999/02/22-rdf-syntax-ns#type", "http://www.w3.org/2002/07/owl#Class"),
        (FOCUS, "http://www.w3.org/2000/01/rdf-schema#subClassOf", "https://example.org/Agent"),
        (FOCUS, "http://www.w3.org/2000/01/rdf-schema#label", '"Person"@en'),
    ]
    document = oucd.neighborhood(triples, FOCUS, prefixes=PREFIXES)
    assert [e["to"]["label"] for e in document["diagram"]["edges"]] == ["ex:Agent"]


def test_projection_plantuml_and_description():
    document = oucd.neighborhood(TURTLE, FOCUS, prefixes=PREFIXES)
    uml = oucd.projection(document)
    assert uml["schema"] == 3
    association = next(r["association"] for r in uml["relations"] if "association" in r)
    assert association["target_multiplicity"] == "1..*"
    assert association["tags"] == ["qualified"]
    source = oucd.to_plantuml(document)
    assert source.startswith("@startuml") and source.endswith("@enduml\n")
    assert oucd.description(document).startswith("UML class diagram of")


def test_native_svg_needs_no_java():
    document = oucd.neighborhood(TURTLE, FOCUS, prefixes=PREFIXES)
    svg = oucd.render_svg(document)
    assert svg.startswith("<svg")
    assert "<svg" in oucd.render_svg(document, fixed_colors=True)


def test_fact_limit_and_errors():
    limited = oucd.neighborhood(TURTLE, FOCUS, fact_limit=1, prefixes=PREFIXES)
    assert len(limited["diagram"]["edges"]) <= 1
    with pytest.raises(oucd.OwlUmlError):
        oucd.neighborhood(TURTLE, FOCUS, fact_limit=0)
    with pytest.raises(oucd.OwlUmlError):
        oucd.neighborhood("not turtle", FOCUS)
    with pytest.raises(oucd.OwlUmlError):
        oucd.projection({"schema": 1})


@pytest.mark.skipif(not os.environ.get("OWL_UML_RENDER_TEST"), reason="needs Java")
def test_plantuml_rendering_with_java():
    document = oucd.neighborhood(TURTLE, FOCUS, prefixes=PREFIXES)
    svg = oucd.render_plantuml_svg(oucd.to_plantuml(document), cache_dir=os.environ["OWL_UML_RENDER_TEST"])
    assert "<svg" in svg
