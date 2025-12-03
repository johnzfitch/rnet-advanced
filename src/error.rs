use pyo3::{
    PyErr, create_exception,
    exceptions::{PyException, PyRuntimeError, PyStopAsyncIteration, PyStopIteration},
};
use wreq::header;

const RACE_CONDITION_ERROR_MSG: &str = r#"Due to Rust's memory management with borrowing,
you cannot use certain instances multiple times as they may be consumed.

This error can occur in the following cases:
1) You passed a non-clonable instance to a function that requires ownership.
2) You attempted to use a method that consumes ownership more than once (e.g., reading a response body twice).
3) You tried to reference an instance after it was borrowed.

Potential solutions:
1) Avoid sharing instances; create a new instance each time you use it.
2) Refrain from performing actions that consume ownership multiple times.
3) Change the order of operations to reference the instance before borrowing it.
"#;

// System-level and runtime errors
// DNS resolution failure (e.g., domain not found, resolver timeout)
create_exception!(exceptions, DNSResolverError, PyRuntimeError);
// Panic from Rust code (should rarely occur in production)
create_exception!(exceptions, RustPanic, PyException);

// Network connection errors
// Failed to establish TCP connection (e.g., connection refused, host unreachable)
create_exception!(exceptions, ConnectionError, PyException);
// Connection was reset by peer (TCP RST received)
create_exception!(exceptions, ConnectionResetError, PyException);
// TLS/SSL error (e.g., certificate validation, handshake failure)
create_exception!(exceptions, TlsError, PyException);

// HTTP protocol and request/response errors
// Generic HTTP request error (also used as fallback for unclassified errors)
create_exception!(exceptions, RequestError, PyException);
// HTTP response status indicates error (from error_for_status)
create_exception!(exceptions, StatusError, PyException);
// Too many redirects or redirect policy violation
create_exception!(exceptions, RedirectError, PyException);
// Request or connection timeout exceeded
create_exception!(exceptions, TimeoutError, PyException);

// Data processing and encoding errors
// Error reading/writing request or response body
create_exception!(exceptions, BodyError, PyException);
// Failed to decode response body (e.g., invalid UTF-8, compression error)
create_exception!(exceptions, DecodingError, PyException);

// Configuration and builder errors
// Error building HTTP request or response (e.g., invalid headers, malformed URI)
create_exception!(exceptions, BuilderError, PyException);

// Protocol upgrade and WebSocket errors
// Failed to upgrade connection (e.g., HTTP -> WebSocket, HTTP/1 -> HTTP/2)
create_exception!(exceptions, UpgradeError, PyException);
// WebSocket-specific error (e.g., invalid frame, protocol violation)
create_exception!(exceptions, WebSocketError, PyException);

// Input validation and parsing errors
// Invalid URL format or parsing error
create_exception!(exceptions, URLParseError, PyException);

/// Maps wreq::Error to appropriate Python exception types.
///
/// This macro checks each error predicate in sequence and returns the
/// corresponding Python exception. If no specific predicate matches,
/// it falls back to a generic RequestError with full error details.
///
/// The fallback was changed from UpgradeError to RequestError because:
/// - UpgradeError is too specific (only for protocol upgrades)
/// - RequestError is more generic and appropriate for uncategorized HTTP errors
/// - Preserves backward compatibility while providing better error context
macro_rules! wrap_error {
    ($error:expr, $($variant:ident => $exception:ident),*) => {
        {
            $(
                if $error.$variant() {
                    return $exception::new_err(format!(concat!(stringify!($variant), " error: {:?}"), $error));
                }
            )*
            // Fallback for errors that don't match any specific predicate.
            // Uses RequestError as it's more appropriate than UpgradeError for generic HTTP errors.
            RequestError::new_err(format!("Unclassified HTTP error: {:?}", $error))
        }
    };
}

/// Unified error enum for all error types in rnet.
///
/// Each variant maps to a specific Python exception type to maintain
/// backward compatibility with existing Python code.
#[derive(Debug)]
pub enum Error {
    /// Memory management error due to Rust borrowing rules.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Occurs when attempting to use consumed instances multiple times
    /// or violating Rust's ownership rules in ways visible to Python.
    Memory,

    /// Synchronous iterator exhausted.
    ///
    /// Maps to: PyStopIteration
    ///
    /// Signals that a synchronous iterator has no more items to yield.
    StopIteration,

    /// Asynchronous iterator exhausted.
    ///
    /// Maps to: PyStopAsyncIteration
    ///
    /// Signals that an async iterator has no more items to yield.
    StopAsyncIteration,

    /// WebSocket connection has been disconnected.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Occurs when attempting to use a WebSocket after it has been closed.
    WebSocketDisconnected,

    /// Invalid HTTP header name.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Example: header name contains invalid characters or is empty.
    InvalidHeaderName(header::InvalidHeaderName),

    /// Invalid HTTP header value.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Example: header value contains control characters or is malformed.
    InvalidHeaderValue(header::InvalidHeaderValue),

    /// Timeout error from tokio runtime.
    ///
    /// Maps to: TimeoutError (custom Python exception)
    ///
    /// Occurs when an operation exceeds its configured timeout duration.
    Timeout(tokio::time::error::Elapsed),

    /// HTTP builder error.
    ///
    /// Maps to: BuilderError (custom Python exception)
    ///
    /// Occurs when constructing HTTP requests/responses with invalid data.
    Builder(http::Error),

    /// I/O error from standard library.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Example: file operations, network I/O failures.
    IO(std::io::Error),

    /// Cookie parsing error.
    ///
    /// Maps to: DecodingError (custom Python exception)
    ///
    /// Occurs when parsing malformed cookie headers.
    Decode(cookie::ParseError),

    /// JSON serialization/deserialization error.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Example: invalid JSON syntax, type mismatches during serialization.
    Json(serde_json::Error),

    /// Form URL encoding error.
    ///
    /// Maps to: PyRuntimeError
    ///
    /// Occurs when encoding form data fails.
    Form(serde_urlencoded::ser::Error),

    /// Wrapped wreq library error.
    ///
    /// Maps to: Various custom Python exceptions based on error type
    /// (see wrap_error! macro for specific mappings)
    ///
    /// This is the main HTTP client error type that encompasses:
    /// - Connection errors (DNS, TCP, TLS)
    /// - Request/response errors
    /// - Protocol errors (HTTP/1, HTTP/2)
    /// - Timeout and redirect errors
    /// - Body encoding/decoding errors
    /// - WebSocket and upgrade errors
    Library(wreq::Error),
}

impl From<Error> for PyErr {
    fn from(err: Error) -> Self {
        match err {
            Error::Memory => PyRuntimeError::new_err(RACE_CONDITION_ERROR_MSG),
            Error::StopIteration => PyStopIteration::new_err("The iterator is exhausted"),
            Error::StopAsyncIteration => {
                PyStopAsyncIteration::new_err("The async iterator is exhausted")
            }
            Error::WebSocketDisconnected => {
                PyRuntimeError::new_err("The WebSocket has been disconnected")
            }
            Error::InvalidHeaderName(err) => {
                PyRuntimeError::new_err(format!("Invalid header name: {err:?}"))
            }
            Error::InvalidHeaderValue(err) => {
                PyRuntimeError::new_err(format!("Invalid header value: {err:?}"))
            }
            Error::Timeout(err) => TimeoutError::new_err(format!("Timeout error: {err:?}")),
            Error::IO(err) => PyRuntimeError::new_err(format!("IO error: {err:?}")),
            Error::Decode(err) => DecodingError::new_err(format!("Decode error: {err:?}")),
            Error::Builder(err) => BuilderError::new_err(format!("Builder error: {err:?}")),
            Error::Json(err) => PyRuntimeError::new_err(format!("JSON error: {err:?}")),
            Error::Form(err) => PyRuntimeError::new_err(format!("Form error: {err:?}")),
            Error::Library(err) => wrap_error!(err,
                is_body => BodyError,
                is_tls => TlsError,
                is_websocket => WebSocketError,
                is_connect => ConnectionError,
                is_connection_reset => ConnectionResetError,
                is_decode => DecodingError,
                is_redirect => RedirectError,
                is_timeout => TimeoutError,
                is_status => StatusError,
                is_request => RequestError,
                is_builder => BuilderError,
                is_upgrade => UpgradeError
            ),
        }
    }
}

impl From<header::InvalidHeaderName> for Error {
    fn from(err: header::InvalidHeaderName) -> Self {
        Error::InvalidHeaderName(err)
    }
}

impl From<header::InvalidHeaderValue> for Error {
    fn from(err: header::InvalidHeaderValue) -> Self {
        Error::InvalidHeaderValue(err)
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::IO(err)
    }
}

impl From<wreq::Error> for Error {
    fn from(err: wreq::Error) -> Self {
        Error::Library(err)
    }
}

impl From<tokio::time::error::Elapsed> for Error {
    fn from(err: tokio::time::error::Elapsed) -> Self {
        Error::Timeout(err)
    }
}
