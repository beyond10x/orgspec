//! The orgspec checker.
//!
//! - [`check::check_design`] holds an organization design (`orgspec-organization/1`) to the
//!   structural rules of every design and to the rules of the organization types it names.
//! - [`check::check_type`] holds an organization type (`orgspec-type/1`) to the types it extends.
//! - [`simulate::compare`] runs the decision-queue model and the work model of `orgspec-sim` on
//!   several designs under one load.
//! - [`render::render`] draws designs, their findings, a change and a simulation into a static
//!   site that loads nothing from elsewhere.
//!
//! The formats and the rules are described in `design/building-blocks.md` and
//! `design/organization-types.md`. The blocks and their fields are data in [`blocks`].

pub mod assignments;
pub mod blocks;
pub mod change;
pub mod check;
pub mod design;
pub mod draw;
pub mod graph;
pub mod node;
pub mod render;
pub mod routes;
pub mod rules;
pub mod simulate;
pub mod structure;
pub mod types;
pub mod typeset;
