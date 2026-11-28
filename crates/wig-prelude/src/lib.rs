pub mod intrinsic;

pub use crate::intrinsic::INTRINSIC;
pub use crate::intrinsic::INTRINSICS;
pub use crate::intrinsic::intrinsic;

pub const MODULE: &str = "prelude";

pub const PATH: &str = "prelude.wig";

pub const SOURCE: &str = include_str!("prelude.wig");
