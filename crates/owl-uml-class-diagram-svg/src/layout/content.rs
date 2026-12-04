//! The measured text content of one box.
use crate::{
    scene::{BoxShape, ClassBox, Link, Stereotype},
    text::{Font, Weight, Wrapper},
};

pub(crate) const NAME: Font = Font::new(14.0, Weight::Regular);
pub(crate) const FOCUS_NAME: Font = Font::new(14.0, Weight::Bold);
pub(crate) const SMALL: Font = Font::new(12.0, Weight::Regular);
pub(crate) const MEMBER: Font = Font::new(13.0, Weight::Regular);
pub(crate) const LABEL: Font = Font::new(12.0, Weight::Regular);
const PAD_X: f64 = 10.0;
const PAD_Y: f64 = 6.0;
const NAME_WIDTH: f64 = 190.0;
const MEMBER_WIDTH: f64 = 400.0;
const NOTE_WIDTH: f64 = 250.0;
const MIN_WIDTH: f64 = 90.0;
const FOLD: f64 = 10.0;
const CONTINUATION: f64 = 12.0;

/// One line of text with its font, offset from the box origin.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) text:     String,
    pub(crate) font:     Font,
    /// The baseline, from the top of the box.
    pub(crate) baseline: f64,
    /// The left edge, from the left of the box; centred lines use the
    /// box centre instead.
    pub(crate) indent:   f64,
    pub(crate) centred:  bool,
    pub(crate) link:     Option<Link>,
    pub(crate) italic:   bool,
}

/// A box's measured lines, its header height and its natural size.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Content {
    pub(crate) lines:     Vec<Line>,
    /// The bottom of the name compartment, when members follow.
    pub(crate) separator: Option<f64>,
    pub(crate) width:     f64,
    pub(crate) height:    f64,
    pub(crate) note:      bool,
}
impl Content {
    pub(crate) fn measure(class_box: &ClassBox, focus: bool) -> Self {
        match class_box.shape {
            BoxShape::Note => Self::note(class_box),
            BoxShape::Class => Self::class(class_box, focus),
        }
    }

    fn class(class_box: &ClassBox, focus: bool) -> Self {
        let mut builder = Builder::default();
        builder.advance(PAD_Y);
        let name_font = if focus { FOCUS_NAME } else { NAME };
        match class_box.stereotype {
            // The placeholder is named by its stereotype alone.
            Some(Stereotype::Any) => {
                builder.centred(Stereotype::Any.to_string(), name_font, false)
            },
            stereotype => {
                if let Some(stereotype) = stereotype {
                    builder.centred(stereotype.to_string(), SMALL, true);
                }
                for line in
                    Wrapper::new(name_font, NAME_WIDTH).lines(&class_box.name)
                {
                    builder.centred(line, name_font, false);
                }
            },
        }
        if let Some(from) = &class_box.from {
            builder.centred(format!("(from {from})"), SMALL, true);
        }
        builder.advance(PAD_Y);
        let rows = class_box.members.len() + class_box.constraints.len();
        let separator = (rows > 0).then_some(builder.y);
        if rows > 0 {
            builder.advance(PAD_Y);
            let wrapper = Wrapper::new(MEMBER, MEMBER_WIDTH);
            for member in &class_box.members {
                builder.row(&wrapper, &member.text(), member.link.as_ref());
            }
            for constraint in &class_box.constraints {
                builder.row(&wrapper, &constraint.to_string(), None);
            }
            builder.advance(PAD_Y);
        }
        Self {
            width: (builder.width + 2.0 * PAD_X).max(MIN_WIDTH).ceil(),
            height: builder.y.ceil(),
            lines: builder.lines,
            separator,
            note: false,
        }
    }

    fn note(class_box: &ClassBox) -> Self {
        let mut builder = Builder::default();
        builder.advance(PAD_Y + 2.0);
        for line in Wrapper::new(SMALL, NOTE_WIDTH).lines(&class_box.name) {
            builder.left(line, SMALL, PAD_X, None);
        }
        builder.advance(PAD_Y + 2.0);
        Self {
            width:     (builder.width + 2.0 * PAD_X + FOLD).ceil(),
            height:    builder.y.ceil(),
            lines:     builder.lines,
            separator: None,
            note:      true,
        }
    }
}

#[derive(Default)]
struct Builder {
    lines: Vec<Line>, // bounded: rows per box are capped.
    y:     f64,
    width: f64,
}
impl Builder {
    fn advance(&mut self, by: f64) { self.y += by; }

    fn centred(&mut self, text: String, font: Font, italic: bool) {
        self.push(text, font, 0.0, true, None, italic);
    }

    fn left(
        &mut self,
        text: String,
        font: Font,
        indent: f64,
        link: Option<&Link>,
    ) {
        self.push(text, font, indent, false, link, false);
    }

    fn row(&mut self, wrapper: &Wrapper, text: &str, link: Option<&Link>) {
        for (index, line) in wrapper.lines(text).into_iter().enumerate() {
            let indent = if index == 0 {
                PAD_X
            } else {
                PAD_X + CONTINUATION
            };
            self.left(line, MEMBER, indent, link);
        }
    }

    fn push(
        &mut self,
        text: String,
        font: Font,
        indent: f64,
        centred: bool,
        link: Option<&Link>,
        italic: bool,
    ) {
        let baseline = self.y + font.ascent();
        self.width = self
            .width
            .max(font.width(&text) + indent - PAD_X.min(indent));
        self.y += font.line_height();
        self.lines.push(Line {
            text,
            font,
            baseline,
            indent,
            centred,
            link: link.cloned(),
            italic,
        });
    }
}
