pub mod intrinsic;
pub mod types;

pub use crate::intrinsic::INTRINSIC;
pub use crate::intrinsic::INTRINSICS;
pub use crate::intrinsic::intrinsic;
pub use crate::types::TYPES;

pub const MODULE: &str = "prelude";

pub const PATH: &str = "prelude.wig";

pub const SOURCE: &str = include_str!("prelude.wig");
