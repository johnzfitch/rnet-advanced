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
│   │   ├── stream.rs   # Streaming bodies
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
├── http2.rs            # HTTP/2 settings, priorities
├── http1.rs            # HTTP/1 options
├── error.rs            # Error taxonomy (150 lines)
├── macros.rs           # extract_option!, apply_option!, define_enum!
├── buffer.rs           # Zero-copy buffer (6 unsafe blocks)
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

## Key Patterns

### PyO3 Bindings
- `#[pyclass]` structs wrap wreq types: `pub struct Client(wreq::Client)`
- `#[pymethods]` expose Python API
- `pyo3-async-runtimes` for async/await support

### Macro System (src/macros.rs)
- `extract_option!(py, kwargs, name, Type)` - Extract from Python kwargs
- `apply_option!(builder, option, method)` - Apply to builder if Some
- `define_enum!(Name, Variant1, Variant2)` - Generate Python-compatible enums

### Error Handling (src/error.rs)
- `wrap_error!` macro maps wreq errors to Python exceptions
- Error taxonomy: System, Headers, Network, Data, Protocol

### Connection Pooling
- Configurable via `pool_idle_timeout`, `pool_max_idle_per_host`, `pool_max_size`
- TCP keepalive with retries and user timeout

## Known Issues & Improvement Areas

### High Priority
1. **No WebSocket tests** - `src/client/resp/ws.rs` has 0% test coverage
2. **Error context lost** - `src/error.rs:81-119` falls through to generic UpgradeError
3. **No HTTP/2 validation** - Builder allows incompatible settings

### Medium Priority
4. **No pool metrics** - No way to monitor connection pool health
5. **Macro complexity** - Heavy macro usage reduces IDE support
6. **Streaming errors** - `src/client/body/stream.rs` returns generic StopIteration

### Code Smells
- 6 unsafe blocks in `src/buffer.rs` (documented but review periodically)
- Wrapper chaining: `BlockingClient(Client(wreq::Client))`
- `Arc<ArcSwapOption<Body>>` pattern instead of standard `Arc<Mutex<>>`
- All tests have `@pytest.mark.flaky(reruns=3)` - reliability concern

## Multi-Agent Improvement System

This repo uses a coordinated multi-agent system for improvements:

### Execution Phases

```
Phase 1 (Foundation):
  └── Macro Refactoring Agent (affects all files)
  └── Error Handling Agent (src/error.rs)

Phase 2 (Core):
  ├── HTTP/2 Validation Agent (src/http2.rs, src/client.rs)
  ├── Pool Metrics Agent (src/client.rs)
  └── Streaming Error Agent (src/client/body/stream.rs)

Phase 3 (Tests & Review):
  ├── WebSocket Test Agent (tests/websocket_test.py)
  ├── Test Coverage Agent (tests/*.py)
  └── Unsafe Code Review Agent (src/buffer.rs)

Phase 4 (Quality):
  └── Code Reviewer Agent (conflict detection)

Phase 5 (Resolution):
  └── All agents reconcile conflicts
```

### Conflict Hotspots
- `src/error.rs`: Error Handling + Streaming Error agents
- `src/client.rs`: Pool Metrics + HTTP/2 Validation agents
- `src/macros.rs`: Macro agent affects all macro users

## Testing

```bash
# All tests
pytest tests/ -v

# Specific module
pytest tests/request_test.py -v

# With coverage
pytest tests/ --cov=rnet --cov-report=html
```

**Test Coverage Gaps**:
- WebSocket protocol (0%)
- HTTP/2 settings (0%)
- Browser emulation profiles (0%)
- Error handling paths (0%)
- Concurrency/load testing (0%)

## Security Notes

- SSLKEYLOGFILE enabled via env var - dev only
- Certificate validation enabled by default
- No hardcoded secrets
- Uses BoringSSL via wreq
