# Example Turtle input

Save this Turtle example as `example.ttl`. Both examples render the
neighbourhood of `https://example.org/Person` to `person.svg`.

```turtle
@prefix ex: <https://example.org/> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

ex:Person a owl:Class .
ex:Employee a owl:Class ; rdfs:subClassOf ex:Person .
```
