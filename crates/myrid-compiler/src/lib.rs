//! Project discovery, TSX lowering, and static output generation for Myrid.

mod config;
mod error;
mod graph;
mod module;
mod output;
mod tsx;

pub use error::{MyridError, SourceLocation};
pub use output::{BuildReport, build_project};
