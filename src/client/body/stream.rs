//! # Streaming Body Operations
//!
//! This module provides streaming support for HTTP response bodies with enhanced
//! error handling and progress tracking.
//!
//! ## Error Scenarios
//!
//! The streaming implementation differentiates between several error conditions:
//!
//! ### 1. Normal End of Stream (EOF)
//! - **Condition**: All response data has been successfully read
//! - **Behavior**: Raises `StopIteration` (sync) or `StopAsyncIteration` (async)
//! - **Example**: Reading a 1KB file completes successfully
//! - **Recovery**: No recovery needed - this is normal completion
//!
//! ### 2. Timeout Error
//! - **Condition**: Stream reading exceeded configured timeout
//! - **Behavior**: Raises `TimeoutError` with transfer progress
//! - **Example**: "Stream timeout error (transferred 5120 of 10240 bytes, 50% complete)"
//! - **Recovery**: Can retry with larger timeout or resume from last position if supported
//!
//! ### 3. Connection Lost
//! - **Condition**: Network connection dropped mid-transfer
//! - **Behavior**: Raises `ConnectionResetError` with bytes transferred
//! - **Example**: "Stream connection lost error (transferred 3456 bytes)"
//! - **Recovery**: Can attempt to resume transfer using HTTP Range headers
//!
//! ### 4. Decoding Error
//! - **Condition**: Failed to decode/decompress stream data
//! - **Behavior**: Raises `DecodingError` with progress information
//! - **Example**: Invalid gzip compression in the stream
//! - **Recovery**: No recovery - data is corrupted. May need to re-request without compression
//!
//! ### 5. Generic Body Read Error
//! - **Condition**: Any other error during body reading
//! - **Behavior**: Raises `BodyError` with context
//! - **Example**: Protocol errors, malformed chunks, etc.
//! - **Recovery**: Depends on specific error - may need to re-request
//!
//! ## Progress Tracking
//!
//! All errors include:
//! - **bytes_transferred**: How many bytes were successfully read before failure
//! - **expected_bytes**: Total expected bytes (from Content-Length header, if available)
//! - **percentage**: Completion percentage (if expected_bytes is known)
//!
//! This information enables:
//! - Partial data recovery (if application buffered the data)
//! - Resume capability using HTTP Range requests
//! - Progress monitoring and retry logic
//! - Better user feedback about download state
//!
//! ## Example Usage
//!
//! ```python
//! import rnet
//!
//! try:
//!     response = await client.get("https://example.com/large-file.zip")
//!     async for chunk in response.stream():
//!         # Process chunk
//!         pass
//! except rnet.TimeoutError as e:
//!     # Error message includes: "transferred X of Y bytes, Z% complete"
//!     print(f"Download timed out: {e}")
//!     # Can attempt resume with Range header
//! except rnet.ConnectionResetError as e:
//!     print(f"Connection lost: {e}")
//!     # Can retry or resume
//! except rnet.DecodingError as e:
//!     print(f"Data corruption: {e}")
//!     # Need to re-request
//! ```

use std::{
    future,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use bytes::Bytes;
use futures_util::{Stream, StreamExt, TryStreamExt};
use pyo3::{
    IntoPyObjectExt,
    exceptions::PyTypeError,
    intern,
    prelude::*,
    pybacked::{PyBackedBytes, PyBackedStr},
};
use tokio::sync::Mutex;

use crate::{buffer::PyBuffer, error::{Error, StreamErrorContext, StreamErrorKind}};

type BoxedStream<T> = Pin<Box<dyn Stream<Item = T> + Send + 'static>>;

/// Represents a Python streaming body, either synchronous or asynchronous.
pub enum PyStream {
    Sync(Py<PyAny>),
    Async(BoxedStream<Py<PyAny>>),
}

/// A bytes stream response with transfer tracking.
#[pyclass(subclass)]
pub struct Streamer {
    stream: Arc<Mutex<Option<BoxedStream<wreq::Result<Bytes>>>>>,
    /// Total bytes transferred so far
    bytes_transferred: Arc<Mutex<u64>>,
    /// Expected total bytes (from Content-Length, if known)
    expected_bytes: Option<u64>,
}

async fn anext(
    stream: Arc<Mutex<Option<BoxedStream<wreq::Result<Bytes>>>>>,
    bytes_transferred: Arc<Mutex<u64>>,
    expected_bytes: Option<u64>,
    error: fn() -> Error,
) -> PyResult<PyBuffer> {
    let val = stream
        .lock()
        .await
        .as_mut()
        .ok_or_else(error)?
        .try_next()
        .await;

    match val {
        Ok(Some(bytes)) => {
            // Update bytes transferred counter
            let byte_count = bytes.len() as u64;
            *bytes_transferred.lock().await += byte_count;
            Ok(PyBuffer::from(bytes))
        }
        Ok(None) => {
            // Normal end of stream - raise StopIteration/StopAsyncIteration
            Err(error().into())
        }
        Err(err) => {
            // Stream error with context
            let transferred = *bytes_transferred.lock().await;
            let kind = StreamErrorKind::from_wreq_error(&err);
            let context = StreamErrorContext::new(kind, transferred, expected_bytes);
            Err(Error::StreamError {
                context,
                source: Box::new(err),
            }
            .into())
        }
    }
}

// ===== impl Streamer =====

impl Streamer {
    /// Create a new [`Streamer`] instance.
    ///
    /// # Arguments
    /// * `stream` - The bytes stream to wrap
    /// * `expected_bytes` - Optional expected total bytes from Content-Length header
    #[inline]
    pub fn new(
        stream: impl Stream<Item = wreq::Result<Bytes>> + Send + 'static,
        expected_bytes: Option<u64>,
    ) -> Streamer {
        Streamer {
            stream: Arc::new(Mutex::new(Some(stream.boxed()))),
            bytes_transferred: Arc::new(Mutex::new(0)),
            expected_bytes,
        }
    }
}

#[pymethods]
impl Streamer {
    #[inline]
    fn __iter__(slf: PyRef<Self>) -> PyRef<Self> {
        slf
    }

    #[inline]
    fn __aiter__(slf: PyRef<Self>) -> PyRef<Self> {
        slf
    }

    #[inline]
    fn __next__(&mut self, py: Python) -> PyResult<PyBuffer> {
        py.detach(|| {
            pyo3_async_runtimes::tokio::get_runtime().block_on(anext(
                self.stream.clone(),
                self.bytes_transferred.clone(),
                self.expected_bytes,
                || Error::StopIteration,
            ))
        })
    }

    #[inline]
    fn __anext__<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        pyo3_async_runtimes::tokio::future_into_py(
            py,
            anext(
                self.stream.clone(),
                self.bytes_transferred.clone(),
                self.expected_bytes,
                || Error::StopAsyncIteration,
            ),
        )
    }

    #[inline]
    fn __enter__(slf: PyRef<Self>) -> PyRef<Self> {
        slf
    }

    #[inline]
    fn __aenter__<'py>(slf: PyRef<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let slf = slf.into_py_any(py)?;
        pyo3_async_runtimes::tokio::future_into_py(py, future::ready(Ok(slf)))
    }

    #[inline]
    fn __exit__<'py>(
        &mut self,
        py: Python,
        _exc_type: &Bound<'py, PyAny>,
        _exc_value: &Bound<'py, PyAny>,
        _traceback: &Bound<'py, PyAny>,
    ) {
        py.detach(|| self.stream.blocking_lock().take());
    }

    #[inline]
    fn __aexit__<'py>(
        &mut self,
        py: Python<'py>,
        _exc_type: &Bound<'py, PyAny>,
        _exc_value: &Bound<'py, PyAny>,
        _traceback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let this = self.stream.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            this.lock()
                .await
                .take()
                .map(drop)
                .map(PyResult::Ok)
                .transpose()
        })
    }
}

// ===== impl PyStream =====

impl FromPyObject<'_, '_> for PyStream {
    type Error = PyErr;

    /// Extracts a [`PyStream`] from a Python object.
    /// Accepts sync or async iterators.
    fn extract(ob: Borrowed<PyAny>) -> PyResult<Self> {
        if ob.hasattr(intern!(ob.py(), "asend"))? {
            pyo3_async_runtimes::tokio::into_stream_v2(ob.to_owned())
                .map(Box::pin)
                .map(|stream| PyStream::Async(stream))
        } else {
            ob.extract::<Py<PyAny>>()
                .map(PyStream::Sync)
                .map_err(Into::into)
        }
    }
}

impl Stream for PyStream {
    type Item = PyResult<Bytes>;

    /// Yields the next chunk from the Python stream as bytes.
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.get_mut() {
            PyStream::Sync(iter) => Python::attach(|py| {
                let next = iter
                    .call_method0(py, intern!(py, "__next__"))
                    .ok()
                    .map(|item| extract_bytes(py, item));
                py.detach(|| Poll::Ready(next))
            }),
            PyStream::Async(stream) => {
                let waker = cx.waker();
                Python::attach(|py| {
                    py.detach(|| stream.as_mut().poll_next(&mut Context::from_waker(waker)))
                        .map(|item| item.map(|item| extract_bytes(py, item)))
                })
            }
        }
    }
}

/// Extracts a [`Bytes`] object from a Python object.
/// Accepts bytes-like or str-like objects, otherwise raises a `TypeError`.
#[inline]
fn extract_bytes(py: Python<'_>, ob: Py<PyAny>) -> PyResult<Bytes> {
    match ob.extract::<PyBackedBytes>(py) {
        Ok(chunk) => Ok(Bytes::from_owner(chunk)),
        Err(_) => ob
            .extract::<PyBackedStr>(py)
            .map(Bytes::from_owner)
            .map_err(|err| {
                PyTypeError::new_err(format!("Stream must yield bytes/str - like objects: {err}"))
            }),
    }
}
