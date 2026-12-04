//! The plain-language description of the drawn UML elements.
use crate::scene::{BoxShape, ClassBox, RelationKind, Scene, Stereotype, Tag};

/// One plain sentence per drawn element, never the underlying triples.
pub(crate) struct Description<'a> {
    scene: &'a Scene,
    text:  String,
}
impl<'a> Description<'a> {
    pub(crate) fn of(scene: &'a Scene) -> String {
        let mut description = Self { scene, text: String::new() };
        description.sentence(format!(
            "UML class diagram of {}",
            scene.focus().name
        ));
        for class_box in &scene.boxes {
            description.class_box(class_box);
        }
        for relation in &scene.relations {
            let name =
                |id| scene.find(id).map_or("", |b: &ClassBox| b.name.as_str());
            let (source, target) =
                (name(&relation.source), name(&relation.target));
            let tags = Self::qualifiers(&relation.tags);
            let sentence = match relation.kind {
                RelationKind::Generalization => {
                    format!("{source} is a kind of {target}{tags}")
                },
                RelationKind::Association { .. } | RelationKind::Dependency => {
                    let subject = if scene
                        .find(&relation.source)
                        .and_then(|b| b.stereotype) ==
                        Some(Stereotype::Any)
                    {
                        "Any resource".to_owned()
                    } else {
                        source.to_owned()
                    };
                    let mut sentence =
                        format!("{subject} is associated with {target}");
                    if let Some(role) = &relation.target_end.role {
                        sentence.push_str(&format!(" by {role}"));
                    }
                    if let Some(m) = relation.target_end.multiplicity {
                        sentence.push_str(&format!(", multiplicity {m}"));
                    }
                    sentence
                        .push_str(&Self::qualifiers(&relation.target_end.tags));
                    if let Some(role) = &relation.source_end.role {
                        sentence.push_str(&format!(
                            ", and {target} reaches {source} by {role}"
                        ));
                    }
                    sentence + &tags
                },
                RelationKind::Constraint => {
                    format!(
                        "{source} and {target} are related by {}",
                        relation.line_text().unwrap_or_default()
                    )
                },
                RelationKind::Anchor => format!("{source} annotates {target}"),
            };
            description.sentence(sentence);
        }
        if scene.limited {
            description.sentence(
                "Further facts are omitted from this bounded view".into(),
            );
        }
        description.text
    }

    fn class_box(&mut self, class_box: &ClassBox) {
        let name = &class_box.name;
        match (class_box.shape, class_box.stereotype) {
            (BoxShape::Note, _) => {
                return self.sentence(format!("Note: {name}"))
            },
            (_, Some(Stereotype::Any)) => {},
            (_, Some(stereotype)) => {
                self.sentence(format!("{name} is marked {}", stereotype.name()))
            },
            (_, None) => {},
        }
        for member in &class_box.members {
            self.sentence(format!("{name} has {}", member.text()));
        }
        for constraint in &class_box.constraints {
            self.sentence(format!("{name} has the constraint {constraint}"));
        }
        let _ = self.scene;
    }

    fn qualifiers(tags: &[Tag]) -> String {
        if tags.is_empty() {
            String::new()
        } else {
            format!(
                ", {}",
                tags.iter().map(Tag::text).collect::<Vec<_>>().join(", ")
            ) // bounded: tags per relation.
        }
    }

    fn sentence(&mut self, sentence: String) {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        self.text.push_str(sentence.trim_end_matches('.'));
        self.text.push('.');
    }
}
