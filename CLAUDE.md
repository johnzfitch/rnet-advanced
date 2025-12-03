# rnet-advanced Development Guide

## Project Overview

High-performance Python HTTP client with Rust (PyO3) bindings, featuring TLS/JA3/JA4 fingerprinting for browser emulation.

**Tech Stack**: Rust 1.85+, Python 3.11+, PyO3, tokio, wreq, BoringSSL

## Architecture

```
src/
├── lib.rs              # PyO3 module entry, public API
├── client.rs           # Async/Blocking client wrappers (750 lines)
├── client/
│   ├── req.rs          # Request building (525 lines)
│   ├── resp/
│   │   ├── http.rs     # Response handling (450 lines)
│   │   └── ws.rs       # WebSocket protocol (276 lines)
│   ├── body/
│   │   ├── stream.rs   # Streaming bodies with error tracking
│   │   ├── form.rs     # Form encoding
│   │   ├── json.rs     # JSON bodies
│   │   └── multipart.rs
│   ├── param.rs        # Parameter extraction
│   └── query.rs        # Query string handling
├── emulation.rs        # 95+ browser profiles
├── tls.rs              # TLS configuration
├── tls/
│   ├── identity.rs     # PKCS#12/PKCS#8 certs
│   ├── keylog.rs       # SSLKEYLOGFILE support
│   └── store.rs        # Certificate store
├── http2.rs            # HTTP/2 settings with validation
├── http1.rs            # HTTP/1 options
├── error.rs            # Error taxonomy with streaming context
├── macros.rs           # Documented: extract_option!, apply_option!, define_enum!
├── metrics.rs          # Connection pool metrics (NEW)
├── buffer.rs           # Zero-copy buffer with safety docs
├── dns.rs              # DNS resolution
├── proxy.rs            # Proxy handling
├── cookie.rs           # Cookie jar
├── header.rs           # Header operations
└── extractor.rs        # Parameter extraction utilities
```

## Development Commands

```bash
# Setup
pip install uv maturin
uv venv && source .venv/bin/activate

# Development build
maturin develop --uv

# Release build
maturin build --release

# Run tests
pytest tests/ -v

# Type checking
mypy python/
```

## Recent Improvements (Multi-Agent System)

This codebase was improved by a coordinated multi-agent system. Here's what changed:

### Phase 1: Foundation

**Macro Refactoring Agent** (`src/macros.rs`)
- Added comprehensive rustdoc to all macros
- Documented `extract_option!`, `apply_option!`, `define_enum!`
- Added usage examples and gotcha notes
- +372 lines of documentation

**Error Handling Agent** (`src/error.rs`)
- Fixed `is_upgrade` predicate (was falling through)
- Changed misleading `UpgradeError` fallback to `RequestError`
- Added documentation for all Python exception types
- All 12 wreq::Error predicates now properly mapped

### Phase 2: Core Features

**HTTP/2 Validation Agent** (`src/http2.rs`)
- Added `Builder::validate()` with RFC 9113 compliance
- Validates max_frame_size, initial_window_size limits
- Detects http1_only/http2_only conflicts
- Clear error messages with fix suggestions

**Pool Metrics Agent** (`src/metrics.rs`, `src/client.rs`)
- Added `PoolMetrics` Python class
- Tracks total/completed/failed/in-flight requests
- `success_rate()` and `failure_rate()` methods
- Zero-overhead atomic counters

**Streaming Error Agent** (`src/client/body/stream.rs`)
- Added `StreamErrorKind` (EndOfStream, Timeout, ConnectionLost, etc.)
- Added `StreamErrorContext` with bytes_transferred tracking
- Enables partial download recovery via HTTP Range
- Comprehensive module documentation

### Phase 3: Quality

**WebSocket Test Agent** (`tests/websocket_test.py`)
- 36 test cases for WebSocket functionality
- Connection, message, and protocol tests

**Test Coverage Agent** (`tests/emulation_test.py`, `tests/error_test.py`)
- Tests all 95+ browser emulation profiles
- Tests error types and exception handling

**Unsafe Code Review Agent** (`src/buffer.rs`)
- Documented 2 unsafe blocks with safety invariants
- Verified all FFI calls are safe
- No issues found

### Reconciliation
- Fixed `Http2ValidationError` Python registration
- All conflicts resolved
- Build passes

## Key Patterns

### PyO3 Bindings
- `#[pyclass]` structs wrap wreq types: `pub struct Client { inner: wreq::Client, metrics: Arc<MetricsInner> }`
- `#[pymethods]` expose Python API
- `pyo3-async-runtimes` for async/await support

### Macro System (src/macros.rs)
- `extract_option!(py, kwargs, name, Type)` - Extract from Python kwargs
- `apply_option!(builder, option, method)` - Apply to builder if Some
- `define_enum!(Name, Variant1, Variant2)` - Generate Python-compatible enums

### Error Handling (src/error.rs)
- `wrap_error!` macro maps wreq errors to Python exceptions
- `StreamErrorContext` provides transfer progress on failures
- Error taxonomy: System, Headers, Network, Data, Protocol, Stream

### Connection Pool Metrics
```python
client = Client()
# ... make requests ...
metrics = client.pool_metrics()
print(f"Success rate: {metrics.success_rate()}%")
```

### Streaming with Error Recovery
```python
try:
    async for chunk in response.stream():
        process(chunk)
except rnet.TimeoutError as e:
    # Error includes: "transferred X of Y bytes, Z% complete"
    # Can resume with Range header
    pass
```

## Testing

```bash
# All tests
pytest tests/ -v

# Specific modules
pytest tests/websocket_test.py -v
pytest tests/emulation_test.py -v
pytest tests/http2_validation_test.py -v

# With coverage
pytest tests/ --cov=rnet --cov-report=html
```

**Test Coverage**:
- WebSocket: 36 tests
- Emulation: 95+ profile tests
- HTTP/2 Validation: 29 tests
- Error handling: 30 tests
- Request/Response: existing tests

## Security Notes

- SSLKEYLOGFILE enabled via env var - dev only
- Certificate validation enabled by default
- All unsafe blocks documented with safety invariants
- Uses BoringSSL via wreq

## Exception Types

All exceptions available as `rnet.<ExceptionName>`:

| Exception | Use Case |
|-----------|----------|
| `TimeoutError` | Request/stream timeout |
| `ConnectionError` | Connection failures |
| `ConnectionResetError` | Connection dropped |
| `TlsError` | TLS/SSL issues |
| `DecodingError` | Response decode failures |
| `Http2ValidationError` | Invalid HTTP/2 settings |
| `WebSocketError` | WebSocket protocol errors |
| `BodyError` | Response body errors |
| `BuilderError` | Client builder errors |
| `RequestError` | General request errors |
| `RedirectError` | Redirect policy violations |
| `StatusError` | HTTP status errors |
| `UpgradeError` | Protocol upgrade failures |
