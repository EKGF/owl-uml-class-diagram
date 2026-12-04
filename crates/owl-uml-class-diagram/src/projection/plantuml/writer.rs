//! The document frame and drawing order of the PlantUML source.
use crate::projection::{NodeIndex, Placement, Relation, UmlProjection};

const HEADER: &str =
    "@startuml\n!pragma layout smetana\nallowmixing\nleft to right \
     direction\nhide empty members\nhide circle\nskinparam shadowing \
     false\nskinparam backgroundColor transparent\nskinparam defaultFontName \
     Arial\nskinparam defaultFontSize 14\nskinparam ArrowColor \
     #68758A\nskinparam nodesep 30\nskinparam ranksep 45\n";
/// The prefix of the placeholder link each node's hyperlink is written as.
pub(super) const NODE_LINK: &str = "./owl-uml-node/n";

/// A drawn diagram: its PlantUML source and its plain-language description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendering {
    /// The PlantUML source text.
    pub source:      String,
    /// What the diagram draws, in plain language.
    pub description: String,
}
pub(super) struct Writer<'a> {
    pub(super) projection: &'a UmlProjection,
    pub(super) output:     String,
}
impl UmlProjection {
    /// PlantUML source of this projection and its description. Node
    /// hyperlinks are written as `./owl-uml-node/n<index>` placeholders for a
    /// renderer to resolve.
    pub fn to_plantuml(&self) -> Rendering {
        let mut writer = Writer { projection: self, output: String::new() };
        writer.write();
        Rendering {
            source:      writer.output,
            description: self.describe(),
        }
    }
}
impl Writer<'_> {
    fn write(&mut self) {
        let projection = self.projection;
        self.output.push_str(
            &if projection.hierarchy {
                HEADER.replacen(
                    "left to right direction",
                    "top to bottom direction",
                    1,
                )
            } else {
                HEADER.to_owned()
            },
        );
        for drawn in &projection.boxes {
            self.uml_box(drawn);
        }
        if projection
            .relations
            .iter()
            .any(|r| matches!(r, Relation::AnyDomain { .. }))
        {
            self.any_domain();
        }
        for relation in &projection.relations {
            self.relation(relation);
        }
        for (index, note) in projection.notes.iter().enumerate() {
            self.note(index, note);
        }
        self.output.push_str("@enduml\n");
    }
}
/// `n<index>`.
pub(super) fn id(index: NodeIndex) -> String { format!("n{}", index.0) }

/// A line placed like an association, with `head` at the target end.
pub(super) fn arrow(placement: Placement, head: &str, dashed: bool) -> String {
    let body = match placement {
        Placement::Free => "--".to_owned(),
        Placement::Up => "-up-".to_owned(),
        Placement::Down => "-down-".to_owned(),
        Placement::Side => "-right-".to_owned(),
    };
    let body = if dashed { body.replace('-', ".") } else { body };
    format!("{body}{head}")
}
