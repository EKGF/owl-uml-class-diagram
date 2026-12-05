# Use from Python

Install the package in a Python 3.9 or newer environment. To declare it as
a project dependency, add `"owl-uml-class-diagram"` to
`[project].dependencies` in `pyproject.toml`.

```sh
python -m pip install owl-uml-class-diagram
```

Save this as `example.py` beside `[`example.ttl`](example-input.md)` and run `python example.py`.

```python
from pathlib import Path

import owl_uml_class_diagram as oucd

turtle = Path("example.ttl").read_text(encoding="utf-8")
document = oucd.neighborhood(
    turtle, "https://example.org/Person", prefixes={"ex": "https://example.org/"}
)
Path("person.svg").write_text(oucd.render_svg(document), encoding="utf-8")
```

`oucd.projection(document)` returns the structured UML model.
`oucd.to_plantuml(document)` returns PlantUML text. Native SVG and PlantUML
source generation work without Java. `oucd.render_plantuml_svg(source)`
renders PlantUML with a Java runtime.

