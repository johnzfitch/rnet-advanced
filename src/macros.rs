//! Macro utilities for rnet.
//!
//! This module provides three core macro types for common rnet patterns:
//!
//! - [`apply_option!`]: Builder pattern helpers for conditionally applying optional values
//! - [`define_enum!`]: FFI enum generation with PyO3 bindings and conversion methods
//! - [`extract_option!`]: Python object field extraction into Rust structures
//!
//! ## Macro Types
//!
//! ### `apply_option!` - Builder Pattern Helpers
//!
//! Conditionally applies optional values to builder patterns. Supports multiple variants
//! for different use cases (by-value, by-ref, inner unwrapping, transformations, booleans).
//!
//! Common in socket configuration where many options are optional and should only be
//! set if the user provided them.
//!
//! ### `define_enum!` - FFI Enum Generator
//!
//! Generates Rust enums with FFI conversion methods and PyO3 bindings. Creates both
//! `into_ffi()` and `from_ffi()` methods for safe bidirectional conversion between
//! Rust enums and nng's C enums.
//!
//! Supports both runtime (`define_enum!`) and const-friendly (`define_enum! const`)
//! variants for use in const contexts.
//!
//! ### `extract_option!` - Python Field Extractor
//!
//! Extracts optional fields from Python objects into Rust parameter structures.
//! Used in PyO3 parameter parsing where Python kwargs need to be mapped to Rust
//! configuration structs.
//!
//! ## Usage Patterns
//!
//! ```ignore
//! // Builder pattern with optional values
//! apply_option!(set_if_some, builder, opts.timeout, set_ms);
//!
//! // FFI enum with automatic conversions
//! define_enum!(SocketType, nng_socket_type, Req, Rep, Pub, Sub);
//!
//! // Python object field extraction
//! extract_option!(py_obj, params, timeout);
//! ```

/// Conditionally applies optional values to builder patterns.
///
/// This macro provides multiple variants for different common patterns when working
/// with builder-style APIs where many options are optional.
///
/// # Variants
///
/// ## `set_if_some` - Apply option by value
///
/// Takes ownership of the value and passes it to the builder method.
///
/// ```ignore
/// // If opts.timeout is Some(100), calls builder.set_ms(100)
/// apply_option!(set_if_some, builder, opts.timeout, set_ms);
/// ```
///
/// ## `set_if_some_ref` - Apply option by reference
///
/// Passes a reference to the value to the builder method.
///
/// ```ignore
/// // If opts.name is Some("foo"), calls builder.set_name(&"foo")
/// apply_option!(set_if_some_ref, builder, opts.name, set_name);
/// ```
///
/// ## `set_if_some_inner` - Apply inner value from newtype
///
/// Unwraps a newtype wrapper (accessing `.0`) before passing to the builder.
///
/// ```ignore
/// // If opts.duration is Some(Duration(100)), calls builder.set_ms(100)
/// apply_option!(set_if_some_inner, builder, opts.duration, set_ms);
/// ```
///
/// ## `set_if_some_map` - Apply with transformation
///
/// Applies a transformation function to the value before passing to the builder.
///
/// ```ignore
/// // If opts.size is Some(1024), calls builder.set_size(1024 * 1024)
/// apply_option!(set_if_some_map, builder, opts.size, set_size, |x| x * 1024);
/// ```
///
/// ## `set_if_some_map_ref` - Apply with transformation by reference
///
/// Applies a transformation function to a reference of the value.
///
/// ```ignore
/// // If opts.addr is Some(addr), calls builder.set_url(&addr.to_string())
/// apply_option!(set_if_some_map_ref, builder, opts.addr, set_url, |a| a.to_string());
/// ```
///
/// ## `set_if_true` - Apply if boolean is true
///
/// Calls a builder method with no arguments if a boolean option is true (or true by default).
///
/// ```ignore
/// // If opts.nonblock is Some(true) or None (defaulting to false), calls builder.nonblock()
/// apply_option!(set_if_true, builder, opts.nonblock, nonblock, false);
/// ```
///
/// ## `set_if_true_with` - Apply value if boolean is true
///
/// Calls a builder method with a specific value if a boolean option is true.
///
/// ```ignore
/// // If opts.enable_feature is true, calls builder.set_feature(FEATURE_X)
/// apply_option!(set_if_true_with, builder, opts.enable_feature, set_feature, false, FEATURE_X);
/// ```
///
/// # Parameters
///
/// - `$builder`: Mutable builder expression (will be reassigned)
/// - `$option`: Option value to check (consumed via `.take()`)
/// - `$method`: Builder method to call if value is present/true
/// - `$transform`: Transformation function (map variants only)
/// - `$default`: Default boolean value (boolean variants only)
/// - `$value`: Value to pass to method (set_if_true_with only)
///
/// # Gotchas
///
/// - **Consumes options**: Uses `.take()` so the option will be None after the macro call
/// - **Builder reassignment**: The builder is reassigned, so it must be mutable
/// - **Move semantics**: `set_if_some` and `set_if_some_inner` take ownership of the value
///
/// # Complexity Note
///
/// ISSUE: Seven similar variants could potentially be reduced with better trait bounds
/// or by using a single variant with different token patterns. However, the current
/// explicit approach provides better error messages at the call site.
macro_rules! apply_option {
    (set_if_some, $builder:expr, $option:expr, $method:ident) => {
        if let Some(value) = $option.take() {
            $builder = $builder.$method(value);
        }
    };
    (set_if_some_ref, $builder:expr, $option:expr, $method:ident) => {
        if let Some(value) = $option.take() {
            $builder = $builder.$method(&value);
        }
    };
    (set_if_some_inner, $builder:expr, $option:expr, $method:ident) => {
        if let Some(value) = $option.take() {
            $builder = $builder.$method(value.0);
        }
    };
    (set_if_some_map, $builder:expr, $option:expr, $method:ident, $transform:expr) => {
        if let Some(value) = $option.take() {
            $builder = $builder.$method($transform(value));
        }
    };
    (set_if_some_map_ref, $builder:expr, $option:expr, $method:ident, $transform:expr) => {
        if let Some(value) = $option.take() {
            $builder = $builder.$method($transform(&value));
        }
    };
    (set_if_true, $builder:expr, $option:expr, $method:ident, $default:expr) => {
        if $option.unwrap_or($default) {
            $builder = $builder.$method();
        }
    };
    (set_if_true_with, $builder:expr, $option:expr, $method:ident, $default:expr, $value:expr) => {
        if $option.unwrap_or($default) {
            $builder = $builder.$method($value);
        }
    };
}

/// Generates FFI-compatible enums with PyO3 bindings and conversion methods.
///
/// This macro creates Rust enums that map to C FFI enums (typically from nng) with
/// automatic `into_ffi()` and `from_ffi()` conversion methods. Also generates PyO3
/// bindings for Python interop.
///
/// # Variants
///
/// ## Basic enum (simple variant names)
///
/// When Rust variant names match FFI variant names:
///
/// ```ignore
/// define_enum!(
///     /// Socket transport type
///     Transport,
///     nng_transport,
///     Tcp, Ipc, Inproc, Websocket
/// );
/// ```
///
/// Generates:
/// - Enum with variants: `Transport::Tcp`, `Transport::Ipc`, etc.
/// - `Transport::into_ffi(self) -> nng_transport`
/// - `Transport::from_ffi(nng_transport) -> Self`
/// - PyO3 `#[pyclass]` bindings
///
/// ## Enum with variant mapping
///
/// When Rust variant names differ from FFI names:
///
/// ```ignore
/// define_enum!(
///     /// Protocol type
///     Protocol,
///     nng_protocol,
///     (Request, NNG_REQ),
///     (Reply, NNG_REP),
///     (Publish, NNG_PUB)
/// );
/// ```
///
/// Maps Rust's `Protocol::Request` to C's `NNG_REQ`, etc.
///
/// ## Const-friendly variant
///
/// For use in const contexts (const fn conversions):
///
/// ```ignore
/// define_enum!(
///     const,
///     /// Socket flag
///     SocketFlag,
///     nng_flag,
///     NonBlocking, Raw
/// );
/// ```
///
/// Generates `const fn into_ffi()` and `const fn from_ffi()` for compile-time usage.
///
/// # Generated Code
///
/// For each enum, generates:
///
/// - **Enum definition** with PyO3 attributes:
///   - `#[pyclass(eq, eq_int, frozen)]` (or without `frozen` for const variant)
///   - `#[derive(Clone, Copy, PartialEq, Eq, Hash)]`
///   - Clippy lints disabled for FFI naming conventions
///
/// - **`into_ffi()` method**: Converts Rust enum to FFI enum
///   - Safe, exhaustive match on all variants
///   - Returns the corresponding FFI enum value
///
/// - **`from_ffi()` method**: Converts FFI enum to Rust enum
///   - Matches known FFI values to Rust variants
///   - Unreachable catch-all for safety (assumes FFI provides valid values)
///
/// # Parameters
///
/// - `$(#[$meta:meta])*`: Doc comments and attributes to apply to the enum
/// - `const` (optional): Keyword to generate const-friendly methods
/// - `$enum_type`: Name of the Rust enum type
/// - `$ffi_type`: Name of the FFI enum type (from nng bindings)
/// - `$variant`: Variant name (when Rust and FFI names match)
/// - `($rust_variant, $ffi_variant)`: Variant mapping (when names differ)
///
/// # Examples
///
/// ```ignore
/// // Simple enum with matching names
/// define_enum!(
///     /// Dialer flags
///     DialerFlag,
///     nng_dialer_flag,
///     NonBlock, SourceAddr
/// );
///
/// let flag = DialerFlag::NonBlock;
/// let ffi_flag = flag.into_ffi();  // nng_dialer_flag::NonBlock
/// let back = DialerFlag::from_ffi(ffi_flag);  // DialerFlag::NonBlock
///
/// // Enum with variant mapping
/// define_enum!(
///     /// Socket type
///     SocketType,
///     nng_socket_type,
///     (Req, NNG_SOCKET_REQ),
///     (Rep, NNG_SOCKET_REP)
/// );
///
/// // Const variant for compile-time usage
/// define_enum!(
///     const,
///     /// Option level
///     OptionLevel,
///     nng_opt_level,
///     Socket, Transport
/// );
///
/// const DEFAULT_LEVEL: nng_opt_level = OptionLevel::Socket.into_ffi();
/// ```
///
/// # Gotchas
///
/// - **Unreachable pattern**: `from_ffi()` uses `unreachable!()` for unknown FFI values.
///   This assumes the FFI layer always provides valid enum values. If this assumption
///   is violated, the program will panic.
///
/// - **PyO3 frozen attribute**: Non-const variants use `frozen` (immutable after creation),
///   const variants omit it to allow more flexibility.
///
/// - **Exhaustiveness**: Both conversion methods use exhaustive matches, so adding new
///   variants to the FFI enum requires updating the macro invocation.
///
/// # Complexity Note
///
/// ISSUE: Four macro rule variants (simple/mapped × const/non-const) create repetition.
/// The macro forwards from simple variants to mapped variants by duplicating the variant
/// name, which works but could be streamlined. However, this provides clear error messages
/// and keeps the implementation straightforward.
macro_rules! define_enum {
    ($(#[$meta:meta])* $enum_type:ident, $ffi_type:ty, $($variant:ident),* $(,)?) => {
        define_enum!($(#[$meta])* $enum_type, $ffi_type, $( ($variant, $variant) ),*);
    };

    ($(#[$meta:meta])* const, $enum_type:ident, $ffi_type:ty, $($variant:ident),* $(,)?) => {
        define_enum!($(#[$meta])* const, $enum_type, $ffi_type, $( ($variant, $variant) ),*);
    };

    ($(#[$meta:meta])* $enum_type:ident, $ffi_type:ty, $(($rust_variant:ident, $ffi_variant:ident)),* $(,)?) => {
        $(#[$meta])*
        #[pyclass(eq, eq_int, frozen)]
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        #[allow(clippy::upper_case_acronyms)]
        pub enum $enum_type {
            $($rust_variant),*
        }

        impl $enum_type {
            pub fn into_ffi(self) -> $ffi_type {
                match self {
                    $(<$enum_type>::$rust_variant => <$ffi_type>::$ffi_variant,)*
                }
            }

            pub fn from_ffi(ffi: $ffi_type) -> Self {
                #[allow(unreachable_patterns)]
                match ffi {
                    $(<$ffi_type>::$ffi_variant => <$enum_type>::$rust_variant,)*
                    _ => unreachable!(),
                }
            }
        }
    };

    ($(#[$meta:meta])* const, $enum_type:ident, $ffi_type:ty, $(($rust_variant:ident, $ffi_variant:ident)),* $(,)?) => {
        $(#[$meta])*
        #[pyclass(eq, eq_int)]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[allow(non_camel_case_types)]
        #[allow(clippy::upper_case_acronyms)]
        pub enum $enum_type {
            $($rust_variant),*
        }

        impl $enum_type {
            pub const fn into_ffi(self) -> $ffi_type {
                match self {
                    $(<$enum_type>::$rust_variant => <$ffi_type>::$ffi_variant,)*
                }
            }

            #[allow(dead_code)]
            pub const fn from_ffi(ffi: $ffi_type) -> Self {
                #[allow(unreachable_patterns)]
                match ffi {
                    $(<$ffi_type>::$ffi_variant => <$enum_type>::$rust_variant,)*
                    _ => unreachable!(),
                }
            }
        }
    };
}

/// Extracts optional fields from Python objects into Rust parameter structures.
///
/// This macro simplifies the common pattern of extracting optional keyword arguments
/// from Python objects (typically dictionaries or kwargs) into Rust configuration
/// structs. It handles PyO3's extraction API and gracefully skips fields that aren't
/// present in the Python object.
///
/// # Usage
///
/// ```ignore
/// // Given a Python object with optional fields:
/// // py_obj = {"timeout": 100, "retries": 3}
///
/// let mut params = ConnectionParams::default();
/// extract_option!(py_obj, params, timeout);   // Sets params.timeout if present
/// extract_option!(py_obj, params, retries);   // Sets params.retries if present
/// extract_option!(py_obj, params, max_size);  // Skips if not in py_obj
/// ```
///
/// # How It Works
///
/// The macro:
/// 1. Attempts to get the field from the Python object using `get_item()`
/// 2. If the field exists, extracts it using PyO3's `.extract()?`
/// 3. Assigns the extracted value to the corresponding Rust struct field
/// 4. If the field is missing, silently continues (no error)
///
/// # Parameters
///
/// - `$ob`: The Python object to extract from (must support `get_item()`)
/// - `$params`: The Rust struct to populate (must have a matching field name)
/// - `$field`: The field name (used both as Python key and Rust field name)
///
/// # Generated Code
///
/// ```ignore
/// extract_option!(py_obj, params, timeout);
/// // Expands to:
/// if let Ok(value) = py_obj.get_item(pyo3::intern!(py_obj.py(), "timeout")) {
///     params.timeout = value.extract()?;
/// }
/// ```
///
/// # Examples
///
/// ```ignore
/// use pyo3::prelude::*;
///
/// #[derive(Default)]
/// struct SocketConfig {
///     timeout: Option<u64>,
///     buffer_size: Option<usize>,
///     nonblock: Option<bool>,
/// }
///
/// fn parse_socket_config(py_obj: &PyAny) -> PyResult<SocketConfig> {
///     let mut config = SocketConfig::default();
///
///     extract_option!(py_obj, config, timeout);
///     extract_option!(py_obj, config, buffer_size);
///     extract_option!(py_obj, config, nonblock);
///
///     Ok(config)
/// }
///
/// // Python usage:
/// // config = {"timeout": 1000, "nonblock": True}
/// // result = parse_socket_config(config)
/// // # result.timeout = Some(1000), result.buffer_size = None, result.nonblock = Some(true)
/// ```
///
/// # Gotchas
///
/// - **Field name must match**: The macro uses `stringify!($field)` as the Python key,
///   so the Rust field name and Python key must be identical. Use snake_case for both.
///
/// - **Type conversion errors propagate**: If the field exists but can't be extracted
///   to the target type, the `?` operator will propagate the error. This is intentional
///   to catch type mismatches early.
///
/// - **Silent on missing fields**: If a field is missing from the Python object, the
///   macro silently continues. This is useful for optional parameters but means typos
///   in field names won't be caught.
///
/// - **Uses intern! for efficiency**: Field names are interned (cached) for better
///   performance in repeated calls, but this requires the Python GIL to be held.
///
/// # Complexity Note
///
/// ISSUE: Currently only supports direct field assignment. Could be extended to support:
/// - Custom extraction functions (e.g., `extract_option!(obj, params, timeout, parse_duration)`)
/// - Field name mapping (e.g., `extract_option!(obj, params, timeout => "timeout_ms")`)
/// - Validation predicates (e.g., `extract_option!(obj, params, size, |x| x > 0)`)
///
/// However, keeping it simple has advantages for maintainability and compile-time error
/// messages. Extensions should be added only when clearly needed across multiple call sites.
macro_rules! extract_option {
    ($ob:expr, $params:expr, $field:ident) => {
        if let Ok(value) = $ob.get_item(pyo3::intern!($ob.py(), stringify!($field))) {
            $params.$field = value.extract()?;
        }
    };
}
