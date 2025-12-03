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
// Invalid HTTP/2 configuration settings
create_exception!(exceptions, Http2ValidationError, PyException);

// Protocol upgrade and WebSocket errors
// Failed to upgrade connection (e.g., HTTP -> WebSocket, HTTP/1 -> HTTP/2)
create_exception!(exceptions, UpgradeError, PyException);
// WebSocket-specific error (e.g., invalid frame, protocol violation)
create_exception!(exceptions, WebSocketError, PyException);

// Input validation and parsing errors
// Invalid URL format or parsing error
create_exception!(exceptions, URLParseError, PyException);

/// Represents the kind of error that occurred during streaming.
///
/// This enum helps differentiate between normal stream completion
/// and actual error conditions during body streaming operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamErrorKind {
    /// Stream ended normally (EOF reached).
    ///
    /// This is a successful completion, not an error condition.
    /// When this occurs, StopIteration/StopAsyncIteration should be raised
    /// following Python iterator protocol.
    EndOfStream,

    /// Network timeout occurred during streaming.
    ///
    /// The operation exceeded its configured timeout while reading data.
    Timeout,

    /// Network connection was lost or reset.
    ///
    /// The underlying connection failed mid-stream (connection reset, broken pipe, etc.).
    ConnectionLost,

    /// Error decoding/decompressing stream data.
    ///
    /// Failed to decode or decompress the stream content (e.g., invalid gzip, bad encoding).
    DecodingError,

    /// Generic body reading error (catch-all).
    ///
    /// Any other error that occurred while reading the response body.
    BodyReadError,
}

impl StreamErrorKind {
    /// Classify a wreq::Error into a StreamErrorKind.
    ///
    /// This helps categorize errors for better error messages and handling.
    pub fn from_wreq_error(err: &wreq::Error) -> Self {
        if err.is_timeout() {
            StreamErrorKind::Timeout
        } else if err.is_connection_reset() || err.is_connect() {
            StreamErrorKind::ConnectionLost
        } else if err.is_decode() {
            StreamErrorKind::DecodingError
        } else if err.is_body() {
            StreamErrorKind::BodyReadError
        } else {
            // Default to body read error for unclassified errors
            StreamErrorKind::BodyReadError
        }
    }

    /// Get a human-readable description of this error kind.
    pub fn description(&self) -> &'static str {
        match self {
            StreamErrorKind::EndOfStream => "end of stream",
            StreamErrorKind::Timeout => "timeout",
            StreamErrorKind::ConnectionLost => "connection lost",
            StreamErrorKind::DecodingError => "decoding error",
            StreamErrorKind::BodyReadError => "body read error",
        }
    }
}

/// Context information for streaming errors.
///
/// Provides detailed information about what went wrong during streaming
/// to enable better error handling and partial data recovery.
#[derive(Debug)]
pub struct StreamErrorContext {
    /// The kind of stream error that occurred
    pub kind: StreamErrorKind,
    /// Number of bytes successfully transferred before the error
    pub bytes_transferred: u64,
    /// Expected total bytes (from Content-Length header, if available)
    pub expected_bytes: Option<u64>,
}

impl StreamErrorContext {
    /// Create a new StreamErrorContext.
    pub fn new(kind: StreamErrorKind, bytes_transferred: u64, expected_bytes: Option<u64>) -> Self {
        Self {
            kind,
            bytes_transferred,
            expected_bytes,
        }
    }

    /// Format a detailed error message including transfer progress.
    pub fn format_message(&self, underlying_error: &wreq::Error) -> String {
        let progress = match self.expected_bytes {
            Some(expected) if expected > 0 => {
                let percent = (self.bytes_transferred as f64 / expected as f64 * 100.0) as u64;
                format!(
                    " (transferred {} of {} bytes, {}% complete)",
                    self.bytes_transferred, expected, percent
                )
            }
            _ => format!(" (transferred {} bytes)", self.bytes_transferred),
        };

        format!(
            "Stream {} error{}: {:?}",
            self.kind.description(),
            progress,
            underlying_error
        )
    }
}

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

    /// Stream error with context about the failure.
    ///
    /// Maps to: Various Python exceptions based on StreamErrorKind
    ///
    /// Provides detailed context about streaming failures including:
    /// - Error kind (timeout, EOF, network error)
    /// - Bytes transferred before failure
    /// - Expected total bytes (if known from Content-Length)
    /// - Underlying error details
    ///
    /// This is used internally by the streaming code to provide better
    /// error messages and enable partial data recovery information.
    StreamError {
        context: StreamErrorContext,
        source: Box<wreq::Error>,
    },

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

    /// HTTP/2 configuration validation error.
    ///
    /// Maps to: Http2ValidationError (custom Python exception)
    ///
    /// Occurs when HTTP/2 settings violate RFC 9113 or have logical conflicts.
    Http2Validation(String),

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
            Error::StreamError { context, source } => {
                // Map stream error to appropriate Python exception based on kind
                let message = context.format_message(&source);
                match context.kind {
                    StreamErrorKind::EndOfStream => {
                        // Normal EOF should not reach here, but handle it gracefully
                        PyRuntimeError::new_err(format!("Unexpected end of stream: {}", message))
                    }
                    StreamErrorKind::Timeout => TimeoutError::new_err(message),
                    StreamErrorKind::ConnectionLost => ConnectionResetError::new_err(message),
                    StreamErrorKind::DecodingError => DecodingError::new_err(message),
                    StreamErrorKind::BodyReadError => BodyError::new_err(message),
                }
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
            Error::Http2Validation(err) => Http2ValidationError::new_err(err),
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
