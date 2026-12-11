//! BMSON format pipeline: schema types, upgrades, and chart conversion.
//!
//! [`model`] owns the v2 schema types plus the private v0/v1 legacy schemas
//! and their upgrades; [`processor`] converts the root schema into the
//! format-agnostic [`Chart`](bmsrs_chart::Chart). The two former crates share
//! this compilation unit; the facade paths `raw::bmson::model` and
//! `raw::bmson::processor` keep their old shapes.

pub mod model;
pub mod processor;
