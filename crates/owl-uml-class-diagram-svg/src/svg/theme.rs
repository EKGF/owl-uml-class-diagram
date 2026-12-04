//! Colours: CSS custom properties with a dark variant, or fixed values.
use crate::text::FAMILY;

/// How the drawing is coloured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Colours from CSS custom properties (`--ouc-*`), switching to dark
    /// values under `prefers-color-scheme: dark`. Hosts may override the
    /// properties on `svg.ouc`.
    #[default]
    Adaptive,
    /// Fixed light colours as presentation attributes, without CSS, for
    /// PDF and Typst embedding.
    Fixed,
}

/// A coloured role in the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Text,
    Muted,
    Line,
    Box,
    BoxStroke,
    Focus,
    FocusStroke,
    Note,
    NoteStroke,
}
impl Role {
    const ALL: [Role; 9] = [
        Role::Text,
        Role::Muted,
        Role::Line,
        Role::Box,
        Role::BoxStroke,
        Role::Focus,
        Role::FocusStroke,
        Role::Note,
        Role::NoteStroke,
    ];

    fn name(self) -> &'static str {
        match self {
            Role::Text => "text",
            Role::Muted => "muted",
            Role::Line => "line",
            Role::Box => "box",
            Role::BoxStroke => "box-stroke",
            Role::Focus => "focus",
            Role::FocusStroke => "focus-stroke",
            Role::Note => "note",
            Role::NoteStroke => "note-stroke",
        }
    }

    fn light(self) -> &'static str {
        match self {
            Role::Text => "#1d2433",
            Role::Muted => "#4f5a6e",
            Role::Line => "#68758a",
            Role::Box => "#ffffff",
            Role::BoxStroke => "#68758a",
            Role::Focus => "#e9edff",
            Role::FocusStroke => "#3b4c9b",
            Role::Note => "#fff8e1",
            Role::NoteStroke => "#a08a3c",
        }
    }

    fn dark(self) -> &'static str {
        match self {
            Role::Text => "#e4e8f1",
            Role::Muted => "#aab3c5",
            Role::Line => "#8f9bb0",
            Role::Box => "#1b2130",
            Role::BoxStroke => "#8f9bb0",
            Role::Focus => "#28345e",
            Role::FocusStroke => "#9fb0f5",
            Role::Note => "#3a3420",
            Role::NoteStroke => "#c9b26a",
        }
    }
}

impl Theme {
    /// Paint attributes: a fill role or none, and an optional stroke role.
    /// Both themes write fixed presentation attributes; the adaptive theme
    /// adds classes whose CSS rules override them with custom properties,
    /// so renderers without CSS variables still draw the light colours.
    pub(crate) fn paint(
        self,
        fill: Option<Role>,
        stroke: Option<Role>,
    ) -> String {
        let mut out = format!(" fill=\"{}\"", fill.map_or("none", Role::light));
        if let Some(stroke) = stroke {
            out.push_str(&format!(" stroke=\"{}\"", stroke.light()));
        }
        if self == Theme::Adaptive {
            let classes: Vec<String> = fill
                .map(|r| format!("f-{}", r.name()))
                .into_iter()
                .chain(stroke.map(|r| format!("s-{}", r.name())))
                .collect(); // bounded: two classes.
            if !classes.is_empty() {
                out.push_str(&format!(" class=\"{}\"", classes.join(" ")));
            }
        }
        out
    }

    /// The style element declaring the custom properties, if any.
    pub(crate) fn style(self) -> String {
        match self {
            Theme::Fixed => String::new(),
            Theme::Adaptive => {
                let declare = |value: fn(Role) -> &'static str| {
                    Role::ALL
                        .iter()
                        .map(|r| format!("--ouc-{}:{}", r.name(), value(*r)))
                        .collect::<Vec<_>>() // bounded: nine roles.
                        .join(";")
                };
                let rules: String = Role::ALL
                    .iter()
                    .map(|r| {
                        format!(
                            ".ouc .f-{n}{{fill:var(--ouc-{n})}}.ouc \
                             .s-{n}{{stroke:var(--ouc-{n})}}",
                            n = r.name()
                        )
                    })
                    .collect();
                format!(
                    "<style>svg.ouc{{{}}}@media \
                     (prefers-color-scheme:dark){{svg.ouc{{{}}}}}svg.ouc \
                     text{{font-family:{}}}{rules}</style>",
                    declare(Role::light),
                    declare(Role::dark),
                    FAMILY,
                )
            },
        }
    }
}
