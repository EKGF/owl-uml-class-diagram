//! The versioned class neighbourhood document and how it is built.
use {
    crate::{
        Diagram,
        Error,
        Node,
        Options,
        PlantUml,
        Views,
        input::Triples,
        projection::{Projector, UmlProjection},
        read,
        schema::{Context, SCHEMA_VERSION},
        store::{Dataset, GraphRole, RevisionView},
    },
    oxrdf::NamedNode,
    serde::{Deserialize, Serialize},
};

const MAX_BYTES: usize = 512 * 1024;

/// The typed UML neighbourhood of one focus class.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassNeighborhood {
    schema:  u32,
    diagram: Diagram,
}
impl ClassNeighborhood {
    /// The neighbourhood of an isolated `focus` class.
    pub fn new(focus: Node) -> Self {
        Self {
            schema:  SCHEMA_VERSION,
            diagram: Diagram {
                focus,
                edges: Vec::new(),
                shapes: Vec::new(),
                axioms: Vec::new(),
                limited: false,
                context: Context::default(),
            },
        }
    }

    /// Read the neighbourhood of `focus` from `triples`.
    pub fn from_triples(
        triples: Triples,
        focus: &NamedNode,
        options: &Options,
    ) -> Result<Self, Error> {
        let dataset = Dataset::new()?;
        triples.load(&dataset)?;
        let assertions =
            RevisionView::new(dataset.clone(), &GraphRole::ASSERTIONS);
        let metadata = RevisionView::new(dataset.clone(), &GraphRole::METADATA);
        let documented = options.documented();
        let diagram = futures::executor::block_on(read::diagram(
            &dataset,
            Views {
                assertions: &assertions,
                metadata:   &metadata,
                language:   options.language(),
            },
            focus,
            options.prefixes(),
            &documented,
            options.fact_limit(),
        ))?;
        Ok(Self { schema: SCHEMA_VERSION, diagram })
    }

    /// The typed neighbourhood.
    pub fn diagram(&self) -> &Diagram { &self.diagram }

    /// Check the schema version and the diagram's budgets and identities.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema != SCHEMA_VERSION {
            return Err(Error::SchemaVersion {
                found:    self.schema,
                expected: SCHEMA_VERSION,
            });
        }
        Diagram::parse(&serde_json::to_string(&self.diagram)?)?;
        Ok(())
    }

    /// Parse and validate a serialized neighbourhood.
    pub fn parse(source: &str) -> Result<Self, Error> {
        if source.len() > MAX_BYTES {
            return Err(Error::TooLarge { limit: MAX_BYTES });
        }
        let parsed: Self = serde_json::from_str(source)?;
        parsed.validate()?;
        Ok(parsed)
    }

    /// The PlantUML source of this neighbourhood and a plain-language
    /// description of what it draws. Node hyperlinks are written as
    /// `./owl-uml-node/n<index>` placeholders for a renderer to resolve.
    pub fn to_plantuml(&self) -> PlantUml { self.projection().to_plantuml() }

    /// The UML reading of this neighbourhood: boxes with members, lines with
    /// their ends, notes and description sentences.
    pub fn projection(&self) -> UmlProjection {
        Projector::new(&self.diagram).project()
    }

    /// Serialize as schema JSON.
    pub fn to_json(&self) -> Result<String, Error> {
        Ok(serde_json::to_string_pretty(self)?)
    }
}
