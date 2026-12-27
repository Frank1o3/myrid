//! Project discovery, TSX lowering, and static output generation for Myrid.

mod config;
mod css;
mod error;
mod first_party;
mod graph;
mod hash;
mod module;
mod npm;
mod output;
mod tsx;

pub use error::{MyridError, SourceLocation};
pub use myrid_analysis as analysis;
pub use output::{BuildReport, CheckReport, OutputInfo, build_project, check_project, output_info};
