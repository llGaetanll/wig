pub mod compile;
pub mod error;
pub mod source;

pub use crate::compile::compile;
pub use crate::error::Error;
pub use crate::source::Source;
pub use wig_eval::Program;
