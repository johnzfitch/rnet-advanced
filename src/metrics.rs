use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

use pyo3::prelude::*;

/// Connection pool metrics and statistics.
///
/// This struct provides basic metrics about request activity. Note that wreq's
/// internal connection pool does not expose detailed pool statistics (active
/// connections, idle connections, etc.), so we track what we can at the
/// application level using atomic counters.
///
/// # Limitations
///
/// The following metrics are **NOT available** because wreq/hyper's connection
/// pool is internal and does not expose them:
/// - Active connection count
/// - Idle connection count
/// - Pool hit rate (reused vs new connections)
/// - Per-host connection statistics
/// - Connection establishment times
///
/// # What We Can Track
///
/// We track request-level metrics using lock-free atomic counters:
/// - Total requests initiated
/// - Total requests completed
/// - Total requests failed
/// - Requests currently in-flight (derived from completed/initiated)
///
/// # Performance
///
/// All metrics use atomic operations with `Relaxed` ordering for minimal
/// performance overhead. These are suitable for monitoring but not for
/// strict synchronization.
///
/// # Example
///
/// ```python
/// client = Client()
/// metrics = client.pool_metrics()
/// print(f"Total requests: {metrics.total_requests}")
/// print(f"In-flight requests: {metrics.in_flight_requests}")
/// print(f"Failed requests: {metrics.failed_requests}")
/// ```
#[derive(Clone)]
pub(crate) struct MetricsInner {
    /// Total number of requests initiated
    pub(crate) requests_initiated: Arc<AtomicU64>,
    /// Total number of requests completed successfully
    pub(crate) requests_completed: Arc<AtomicU64>,
    /// Total number of requests failed
    pub(crate) requests_failed: Arc<AtomicU64>,
}

impl MetricsInner {
    pub(crate) fn new() -> Self {
        Self {
            requests_initiated: Arc::new(AtomicU64::new(0)),
            requests_completed: Arc::new(AtomicU64::new(0)),
            requests_failed: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Increment the initiated requests counter
    /// (Reserved for future request tracking integration)
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn increment_initiated(&self) {
        self.requests_initiated.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment the completed requests counter
    /// (Reserved for future request tracking integration)
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn increment_completed(&self) {
        self.requests_completed.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment the failed requests counter
    /// (Reserved for future request tracking integration)
    #[inline]
    #[allow(dead_code)]
    pub(crate) fn increment_failed(&self) {
        self.requests_failed.fetch_add(1, Ordering::Relaxed);
    }

    /// Get a snapshot of current metrics
    pub(crate) fn snapshot(&self) -> PoolMetrics {
        let initiated = self.requests_initiated.load(Ordering::Relaxed);
        let completed = self.requests_completed.load(Ordering::Relaxed);
        let failed = self.requests_failed.load(Ordering::Relaxed);

        PoolMetrics {
            total_requests: initiated,
            completed_requests: completed,
            failed_requests: failed,
            in_flight_requests: initiated.saturating_sub(completed + failed),
        }
    }
}

impl Default for MetricsInner {
    fn default() -> Self {
        Self::new()
    }
}

/// Connection pool metrics snapshot.
///
/// This struct represents a point-in-time snapshot of request metrics.
/// It is returned by `Client.pool_metrics()`.
///
/// # Attributes
///
/// - `total_requests`: Total number of requests initiated since client creation
/// - `completed_requests`: Number of requests that completed successfully
/// - `failed_requests`: Number of requests that failed with an error
/// - `in_flight_requests`: Number of requests currently in progress
///
/// # Important Notes
///
/// These metrics track **requests**, not underlying TCP connections. The
/// wreq/hyper connection pool manages connections internally and does not
/// expose connection-level statistics.
///
/// ## Why Connection Metrics Are Unavailable
///
/// wreq is built on top of hyper's connection pooling, which:
/// 1. Does not expose pool internals as public API
/// 2. Uses an internal `Pool` type that is not accessible
/// 3. Has metrics planned for the future but not yet implemented (see hyper roadmap)
///
/// If you need detailed connection pool visibility, consider:
/// - Using tower middleware for service-level metrics
/// - Enabling debug logging (`RUST_LOG=wreq=debug`)
/// - Monitoring at the OS level (netstat, ss, etc.)
///
/// # Example
///
/// ```python
/// client = Client()
///
/// # Make some requests
/// for i in range(10):
///     response = client.get(f"https://example.com/item/{i}")
///
/// # Check metrics
/// metrics = client.pool_metrics()
/// print(f"Total: {metrics.total_requests}")
/// print(f"Success: {metrics.completed_requests}")
/// print(f"Failed: {metrics.failed_requests}")
/// print(f"In-flight: {metrics.in_flight_requests}")
/// ```
#[pyclass(frozen)]
#[derive(Clone, Debug)]
pub struct PoolMetrics {
    /// Total number of requests initiated
    #[pyo3(get)]
    pub total_requests: u64,

    /// Number of successfully completed requests
    #[pyo3(get)]
    pub completed_requests: u64,

    /// Number of failed requests
    #[pyo3(get)]
    pub failed_requests: u64,

    /// Number of requests currently in-flight
    #[pyo3(get)]
    pub in_flight_requests: u64,
}

#[pymethods]
impl PoolMetrics {
    /// String representation of metrics
    fn __repr__(&self) -> String {
        format!(
            "PoolMetrics(total={}, completed={}, failed={}, in_flight={})",
            self.total_requests,
            self.completed_requests,
            self.failed_requests,
            self.in_flight_requests
        )
    }

    /// Human-readable string representation
    fn __str__(&self) -> String {
        format!(
            "Pool Metrics:\n  Total Requests: {}\n  Completed: {}\n  Failed: {}\n  In-Flight: {}",
            self.total_requests,
            self.completed_requests,
            self.failed_requests,
            self.in_flight_requests
        )
    }

    /// Get success rate as a percentage (0-100)
    ///
    /// Returns None if no requests have been initiated.
    ///
    /// # Example
    ///
    /// ```python
    /// metrics = client.pool_metrics()
    /// if rate := metrics.success_rate():
    ///     print(f"Success rate: {rate:.2f}%")
    /// ```
    pub fn success_rate(&self) -> Option<f64> {
        if self.total_requests == 0 {
            None
        } else {
            Some((self.completed_requests as f64 / self.total_requests as f64) * 100.0)
        }
    }

    /// Get failure rate as a percentage (0-100)
    ///
    /// Returns None if no requests have been initiated.
    ///
    /// # Example
    ///
    /// ```python
    /// metrics = client.pool_metrics()
    /// if rate := metrics.failure_rate():
    ///     print(f"Failure rate: {rate:.2f}%")
    /// ```
    pub fn failure_rate(&self) -> Option<f64> {
        if self.total_requests == 0 {
            None
        } else {
            Some((self.failed_requests as f64 / self.total_requests as f64) * 100.0)
        }
    }
}
