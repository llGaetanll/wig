pub mod compile;
pub mod error;

pub use crate::compile::compile;
pub use crate::error::Error;
pub use wig_eval::Program;
