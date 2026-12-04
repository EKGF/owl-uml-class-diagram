//! A scene using every notation the renderer draws.
use {
    owl_uml_class_diagram::Cardinality,
    owl_uml_class_diagram_svg::{
        BoxId,
        ClassBox,
        End,
        Link,
        Member,
        Relation,
        RelationKind,
        Scene,
        Stereotype,
        Tag,
    },
};

fn id(name: &str) -> BoxId {
    BoxId::try_new(format!("https://example.org/ledger#{name}")).unwrap()
}

fn link(name: &str) -> Link { Link::try_new(format!("#{name}")).unwrap() }

fn class(name: &str, label: &str) -> ClassBox {
    ClassBox::class(id(name), label).linked(link(name))
}

fn many(lower: u64, upper: Option<u64>) -> owl_uml_class_diagram::Multiplicity {
    Cardinality::try_new(lower, upper)
        .unwrap()
        .multiplicity()
        .unwrap()
}

/// Members, constraints, an enumeration, a note, an inverse pair, {xor}
/// alternatives, a metaclass and a placeholder source.
pub fn rich_scene() -> Scene {
    let focus = class("Entry", "Ledger entry")
        .with_member(
            Member::new("amount")
                .typed("xsd:decimal")
                .with_multiplicity(many(1, Some(1)))
                .linked(link("amount")),
        )
        .with_member(
            Member::new("memo")
                .typed("xsd:string")
                .with_multiplicity(many(0, Some(1))),
        )
        .with_constraint(Tag::No {
            property: "reversal".into(),
            filler:   None,
        });
    let mut scene = Scene::new(focus).unwrap();
    let boxes = [
        class("Record", "Record").with_stereotype(Stereotype::External),
        class("Posting", "Posting"),
        class("Adjustment", "Adjustment"),
        class("Account", "Account"),
        class("Party", "Party").with_member(
            Member::new("name")
                .typed("xsd:string")
                .with_multiplicity(many(1, None)),
        ),
        class("Person", "Person"),
        class("Organization", "Organization"),
        class("Side", "Side")
            .with_stereotype(Stereotype::Enumeration)
            .with_member(Member::new("debit"))
            .with_member(Member::new("credit")),
        ClassBox::class(id("Class"), "Class")
            .with_stereotype(Stereotype::Metaclass),
        ClassBox::class(id("any"), "any").with_stereotype(Stereotype::Any),
        class("Journal", "Journal").from_vocabulary("books"),
        ClassBox::note(
            id("note"),
            "inv: self.amount <> 0 implies self.side->notEmpty()",
        ),
    ];
    for class_box in boxes {
        scene.add_box(class_box).unwrap();
    }
    let relations = [
        Relation::new(
            RelationKind::Generalization,
            id("Entry"),
            id("Record"),
        ),
        Relation::new(
            RelationKind::Generalization,
            id("Posting"),
            id("Entry"),
        )
        .with_tag(Tag::Disjoint),
        Relation::new(
            RelationKind::Generalization,
            id("Adjustment"),
            id("Entry"),
        )
        .with_tag(Tag::Disjoint),
        Relation::new(
            RelationKind::Association { navigable: true },
            id("Entry"),
            id("Account"),
        )
        .with_target_end(
            End::role("posted to")
                .with_multiplicity(many(1, None))
                .with_tag(Tag::Qualified),
        )
        .linked(link("postedTo")),
        Relation::new(
            RelationKind::Association { navigable: false },
            id("Entry"),
            id("Journal"),
        )
        .with_source_end(End::role("records"))
        .with_target_end(
            End::role("recorded in").with_multiplicity(many(1, Some(1))),
        ),
        Relation::new(
            RelationKind::Association { navigable: true },
            id("Entry"),
            id("Person"),
        )
        .with_target_end(End::role("approved by").with_tag(Tag::Xor)),
        Relation::new(
            RelationKind::Association { navigable: true },
            id("Entry"),
            id("Organization"),
        )
        .with_target_end(End::role("approved by").with_tag(Tag::Xor)),
        Relation::new(
            RelationKind::Generalization,
            id("Person"),
            id("Party"),
        ),
        Relation::new(
            RelationKind::Association { navigable: true },
            id("Entry"),
            id("Side"),
        )
        .with_target_end(End::role("side").with_multiplicity(many(1, Some(1)))),
        Relation::new(RelationKind::Constraint, id("Entry"), id("Class"))
            .with_caption("\u{ab}instanceOf\u{bb}"),
        Relation::new(RelationKind::Dependency, id("any"), id("Account"))
            .with_target_end(End::role("audited by")),
        Relation::new(RelationKind::Anchor, id("note"), id("Entry")),
    ];
    for relation in relations {
        scene.add_relation(relation).unwrap();
    }
    scene
}
