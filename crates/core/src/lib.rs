//! Power BI Studio core.
//!
//! Everything that defines a visual lives here: the template catalog, binding
//! rules and validation, SVG rendering for previews, and DAX generation for
//! export. This crate has no UI or platform dependency, so it can be tested on
//! its own and reused by another front end.

pub mod deneb;
pub mod period;
pub mod visual;
