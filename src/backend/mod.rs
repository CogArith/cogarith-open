//! Native backends.
//!
//! Each backend is behind a feature flag so an application that only needs one
//! format does not pay for the others.

#[cfg(feature = "gguf")]
pub mod gguf;

#[cfg(feature = "safetensors")]
pub mod safetensors;
