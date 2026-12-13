//! Image analysis: colour pre-processing, edge/filter primitives and the
//! structure-tensor flow field used to guide brush strokes.
#![allow(dead_code)]

mod color;
mod field;
mod filters;

#[allow(unused_imports)]
pub use color::{apply_color_preprocessing, luma};
pub use field::ImageAnalysis;
pub(crate) use filters::box_blur;
