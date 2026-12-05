# Renderer fixtures

These diagrams come from native SVG output from the renderer’s [regression fixtures](https://github.com/EKGF/owl-uml-class-diagram/tree/main/crates/owl-uml-class-diagram-svg/tests).

## Person hierarchy

A generalization arrow points from Person to its superclass, Agent.

![UML generalization diagram showing Person as a subclass of Agent](person.svg "grapharch:interactive-svg")

## Person relationships

The Person neighbourhood includes associations to Organization and self-associations with qualified multiplicities.

![Person class diagram with works-for, knows, and mentors associations](knows.svg "grapharch:interactive-svg")

## Order relationships

An Order connects to customers, products, invoices, shipments, warehouses, and currencies.

![Order class diagram with its related classes and labelled associations](order.svg "grapharch:interactive-svg")

## Vehicle hierarchy and attributes

The Vehicle diagram shows Car and Truck, inherited context, and typed attributes such as the vehicle identification number.

![Vehicle class diagram with subclasses, external classes, and typed attributes](vehicle.svg "grapharch:interactive-svg")

## Ledger entry

A synthetic scene with typed members, an enumeration, multiplicities and a constraint note.

![Ledger entry UML diagram with debit and credit enumeration values](rich.svg "grapharch:interactive-svg")
