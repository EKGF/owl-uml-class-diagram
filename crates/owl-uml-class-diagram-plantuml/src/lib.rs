#![doc = include_str!("../README.md")]
mod client;
mod download;
mod error;
mod fonts;
mod jar;
mod java;
mod process;
mod renderer;
mod source;
mod svg;
mod temurin;

pub use {
    download::Sha256Digest,
    error::Error,
    fonts::FontMapping,
    jar::{JarSource, PLANTUML_VERSION, PlantUmlJar},
    java::{JAVA_HOME_OVERRIDE, JavaRuntime},
    renderer::{DEFAULT_TIMEOUT, PlantUmlRenderer},
    source::{MAX_SOURCE_BYTES, PlantUmlSource},
    svg::{MAX_SVG_BYTES, NODE_LINK, Svg},
    temurin::JreSource,
};
