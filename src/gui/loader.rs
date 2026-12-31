//! Asynchronous GGUF file loading with progress tracking.
//!
//! This module provides background file loading capabilities for GGUF files with
//! real-time progress reporting and thread-safe result handling. The loading system
//! is designed to keep the UI responsive during potentially long-running file
//! operations while providing detailed progress feedback to users.
//!
//! # Architecture
//!
//! The loading system uses a multi-threaded approach:
//!
//! - **Main Thread**: Handles UI updates and progress display
//! - **Worker Thread**: Performs file I/O and GGUF parsing
//! - **Shared State**: Thread-safe progress and result communication
//!
//! # Progress Tracking
//!
//! Progress is reported through several phases:
//!
//! 1. **File Opening** (5%): Initial file access and validation
//! 2. **Parsing and processing** (5-100%): Metadata section parsing and formatting
//!
//! # Usage
//!
//! ## Basic Async Loading
//!
//! ```rust
//! use inspector_gguf::gui::loader::{load_gguf_metadata_async, LoadingResult};
//! use std::sync::{Arc, Mutex};
//! use std::path::PathBuf;
//!
//! let progress = Arc::new(Mutex::new(0.0f32));
//! let result: LoadingResult = Arc::new(Mutex::new(None));
//! let path = PathBuf::from("model.gguf");
//!
//! // Start async loading (non-blocking)
//! load_gguf_metadata_async(path, progress.clone(), result.clone());
//!
//! // Check progress in UI loop
//! let current_progress = *progress.lock().unwrap();
//! if current_progress >= 1.0 {
//!     if let Some(load_result) = result.lock().unwrap().take() {
//!         match load_result {
//!             Ok(metadata) => println!("Loaded {} entries", metadata.len()),
//!             Err(e) => eprintln!("Loading failed: {}", e),
//!         }
//!     }
//! }
//! ```

use crate::format::load_gguf_metadata_with_full_content_sync;
use std::sync::{Arc, Mutex};
use std::thread;

/// Type alias for thread-safe loading result container.
///
/// This type represents a shared, thread-safe container for loading results that can
/// be accessed from both the worker thread (for writing results) and the main thread
/// (for reading results). The nested structure provides:
///
/// - **Arc<Mutex<...>>**: Thread-safe shared ownership
/// - **Option<...>**: Indicates whether a result is available
/// - **Result<Vec<...>, String>**: Success with metadata or error with message
/// - **Vec<(String, String, `Option<String>`)>**: Metadata entries with key, display value, and optional full content
pub type LoadingResult = Arc<Mutex<Option<Result<Vec<(String, String, Option<String>)>, String>>>>;

/// Represents a single metadata entry from a GGUF file.
///
/// This structure contains both the display-optimized and full content versions
/// of metadata values, allowing the UI to show abbreviated content while preserving
/// access to complete data for detailed viewing or export operations.
///
/// # Fields
///
/// * `key` - The metadata key identifier (e.g., "model.name", "tokenizer.chat_template")
/// * `display_value` - Formatted value optimized for UI display (may be truncated or summarized)
/// * `full_value` - Complete original value for detailed viewing (None if same as display_value)
///
/// # Examples
///
/// ```rust
/// use inspector_gguf::gui::loader::MetadataEntry;
///
/// // Simple metadata entry
/// let entry = MetadataEntry {
///     key: "model.name".to_string(),
///     display_value: "llama-7b-chat".to_string(),
///     full_value: None, // Same as display value
/// };
///
/// // Large content with separate display and full values
/// let large_entry = MetadataEntry {
///     key: "tokenizer.chat_template".to_string(),
///     display_value: "Large template content...".to_string(),
///     full_value: Some("Full template content here...".to_string()),
/// };
/// ```
#[derive(Clone)]
pub struct MetadataEntry {
    /// The metadata key identifier (e.g., "model.name", "tokenizer.chat_template").
    pub key: String,
    /// Formatted value optimized for UI display (may be truncated or summarized).
    pub display_value: String,
    /// Complete original value for detailed viewing (None if same as display_value).
    pub full_value: Option<String>,
}

/// Loads GGUF metadata asynchronously with progress tracking.
///
/// This function initiates background loading of a GGUF file, providing real-time
/// progress updates and thread-safe result delivery. The operation is non-blocking,
/// allowing the UI to remain responsive during file processing.
///
/// # Loading Process
///
/// 1. **File Validation** (5%): Opens and validates file access
/// 2. **GGUF Parsing and Processing** (5-100%): Parses the header/metadata section using Candle and formats metadata entries
///
/// # Progress Reporting
///
/// Progress values have special meanings:
/// - **0.0 to 1.0**: Normal progress from start to completion
/// - **Negative values**: Indicate errors occurred during loading
/// - **1.0**: Loading completed successfully
///
/// # Parameters
///
/// * `path` - Path to the GGUF file to load
/// * `progress` - Shared progress indicator (0.0 to 1.0, negative for errors)
/// * `result` - Shared result container for metadata or error messages
///
/// # Thread Safety
///
/// This function spawns a new thread for file operations. The progress and result
/// parameters use Arc<Mutex<>> for safe cross-thread communication.
///
/// The function integrates with [`crate::format::load_gguf_metadata_with_full_content_sync`]
/// for file parsing and works with [`crate::gui::GgufApp`] for UI integration.
///
/// # Examples
///
/// ## Basic Usage
///
/// ```rust
/// use inspector_gguf::gui::loader::{load_gguf_metadata_async, LoadingResult};
/// use std::sync::{Arc, Mutex};
/// use std::path::PathBuf;
///
/// let progress = Arc::new(Mutex::new(0.0f32));
/// let result: LoadingResult = Arc::new(Mutex::new(None));
/// let path = PathBuf::from("model.gguf");
///
/// // Start loading (returns immediately)
/// load_gguf_metadata_async(path, progress.clone(), result.clone());
///
/// // Monitor progress in your UI loop
/// loop {
///     let current_progress = *progress.lock().unwrap();
///     
///     if current_progress < 0.0 {
///         println!("Loading failed");
///         break;
///     } else if current_progress >= 1.0 {
///         if let Some(load_result) = result.lock().unwrap().take() {
///             match load_result {
///                 Ok(metadata) => println!("Loaded {} entries", metadata.len()),
///                 Err(e) => println!("Error: {}", e),
///             }
///         }
///         break;
///     } else {
///         println!("Progress: {:.1}%", current_progress * 100.0);
///     }
///     
///     std::thread::sleep(std::time::Duration::from_millis(100));
/// }
/// ```
///
/// # Error Handling
///
/// Errors are communicated through both the progress indicator (negative values)
/// and the result container (Err variant). Common error scenarios include:
///
/// - File not found or inaccessible
/// - Invalid GGUF format
/// - Insufficient memory for large files
/// - I/O errors during reading
pub fn load_gguf_metadata_async(
    path: std::path::PathBuf,
    progress: Arc<Mutex<f32>>,
    result: LoadingResult,
) {
    puffin::profile_scope!("load_gguf_metadata_async");

    thread::spawn(move || {
        puffin::profile_scope!("file_loading_thread");
        *progress.lock().unwrap() = 0.05;

        // Parse only the header/metadata section; tensor data is never loaded.
        match load_gguf_metadata_with_full_content_sync(&path) {
            Ok(metadata) => {
                *progress.lock().unwrap() = 1.0;
                *result.lock().unwrap() = Some(Ok(metadata));
            }
            Err(e) => {
                *progress.lock().unwrap() = -1.0;
                *result.lock().unwrap() = Some(Err(format!("Ошибка чтения GGUF: {}", e)));
            }
        }
    });
}
