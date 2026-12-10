//! Unified model loading interface.
//!
//! This crate defines one small surface for loading and running local models:
//!
//! - [`detect_format`] inspects a file and reports [`ModelFormat`];
//! - [`ModelLoader`] implementations load GGUF and SafeTensors artifacts natively;
//! - [`CogarithAdapter`] is the injection point for the `.cogarith` container,
//!   whose parser is **not** part of this crate;
//! - [`LoaderBuilder`] wires the pieces together;
//! - [`permission`] defines the public permission-request/decision contract with a
//!   closed, version-locked reason-code vocabulary (the decision algorithm is private).
//!
//! # Why the `.cogarith` parser lives outside
//!
//! The container is a private artifact format. This crate knows only the file
//! extension and a trait — it does **not** know the container's magic prefix
//! (there is no such constant here). Applications inject a concrete adapter at
//! startup, and that adapter owns format detection for the private container:
//!
//! ```no_run
//! use cogarith_open::{Device, LoaderBuilder, ModelFormat};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # struct MyAdapter;
//! # impl cogarith_open::CogarithAdapter for MyAdapter {
//! #     fn load_model(
//! #         &self,
//! #         _path: &std::path::Path,
//! #         _device: &Device,
//! #     ) -> Result<Box<dyn cogarith_open::LoadedModel>, cogarith_open::LoadError> {
//! #         Err(cogarith_open::LoadError::FormatNotSupported { format: ModelFormat::Cogarith })
//! #     }
//! # }
//! let loader = LoaderBuilder::new()
//!     .with_cogarith_adapter(Box::new(MyAdapter))
//!     .build();
//! # let _ = loader;
//! # Ok(())
//! # }
//! ```
//!
//! Without an adapter, loading a `.cogarith` file returns
//! [`LoadError::FormatNotSupported`]. It never panics and never falls back to a
//! different format.
//!
//! # Feature flags
//!
//! | Feature | Effect |
//! |---|---|
//! | `gguf` | native GGUF reader (candle) |
//! | `safetensors` | native SafeTensors reader (candle) |
//! | `tokenizer` | HuggingFace tokenizer for [`LoadedModel::generate`] |
//! | `inspection` | Optional tensor-level view (`VarBuilderLike` / `load_var_builder`) |

#![forbid(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod backend;
pub mod error;
pub mod format;
pub mod loader;
pub mod permission;
pub mod tokenizer;

pub use error::{InferenceError, LoadError};
pub use format::{detect_format, ModelFormat};
#[cfg(feature = "inspection")]
pub use loader::VarBuilderLike;
pub use loader::{CogarithAdapter, LoadedModel, Loader, LoaderBuilder, ModelLoader};
pub use permission::{
    Action, PermissionDecision, PermissionRequest, ReasonCode, RiskLevel, CONTRACT_VERSION,
};
#[cfg(feature = "tokenizer")]
pub use tokenizer::HuggingFaceTokenizer;
pub use tokenizer::Tokenizer;

pub use candle_core::{DType, Device, Tensor};
