# Multi-Agent Orchestration Plan for rnet Improvements

## Executive Summary

This document specifies a coordinated multi-agent system to improve the rnet codebase. Eight specialized agents work in dependency-ordered phases, monitored by a Code Reviewer agent that detects conflicts for reconciliation.

## Architecture Overview

```
                    ┌─────────────────────────────────────┐
                    │         ORCHESTRATOR                │
                    │   (Coordinates all agents)          │
                    └─────────────────┬───────────────────┘
                                      │
        ┌─────────────────────────────┼─────────────────────────────┐
        │                             │                             │
        ▼                             ▼                             ▼
┌───────────────┐           ┌───────────────┐           ┌───────────────┐
│   PHASE 1     │           │   PHASE 2     │           │   PHASE 3     │
│  Foundation   │    ───►   │     Core      │    ───►   │ Tests/Review  │
├───────────────┤           ├───────────────┤           ├───────────────┤
│ • Macro       │           │ • HTTP/2 Val  │           │ • WebSocket   │
│ • Error       │           │ • Pool Metrics│           │ • Coverage    │
│   Handling    │           │ • Streaming   │           │ • Unsafe Rev  │
└───────────────┘           └───────────────┘           └───────────────┘
                                      │
                                      ▼
                    ┌─────────────────────────────────────┐
                    │       CODE REVIEWER AGENT           │
                    │   (Conflict Detection)              │
                    └─────────────────┬───────────────────┘
                                      │
                                      ▼
                    ┌─────────────────────────────────────┐
                    │       RECONCILIATION PHASE          │
                    │   (All agents resolve conflicts)    │
                    └─────────────────────────────────────┘
```

## Dependency Graph

```
Macro Refactoring ─────────────────────────────────────────┐
        │                                                  │
        ▼                                                  │
Error Handling ──────────────────┐                         │
        │                        │                         │
        ▼                        ▼                         ▼
Streaming Errors          HTTP/2 Validation         Pool Metrics
        │                        │                         │
        └────────────────────────┼─────────────────────────┘
                                 │
                                 ▼
              ┌──────────────────┼──────────────────┐
              │                  │                  │
              ▼                  ▼                  ▼
      WebSocket Tests    Test Coverage      Unsafe Review
```

## File Ownership Matrix

| File                          | Primary Agent      | Secondary Agents     |
|-------------------------------|--------------------|-----------------------|
| `src/macros.rs`               | Macro              | -                     |
| `src/error.rs`                | Error Handling     | Streaming Error       |
| `src/http2.rs`                | HTTP/2 Validation  | -                     |
| `src/client.rs`               | Pool Metrics       | HTTP/2 Validation     |
| `src/client/body/stream.rs`   | Streaming Error    | -                     |
| `src/buffer.rs`               | Unsafe Review      | -                     |
| `tests/websocket_test.py`     | WebSocket Test     | -                     |
| `tests/http2_test.py`         | Test Coverage      | HTTP/2 Validation     |
| `tests/emulation_test.py`     | Test Coverage      | -                     |
| `tests/error_test.py`         | Test Coverage      | Error Handling        |

---

## Agent Specifications

### Agent 1: Macro Refactoring Agent

**Scope**: Improve macro clarity and IDE support in `src/macros.rs`

**Execution Phase**: 1 (Foundation)

**Files Modified**:
- `src/macros.rs` (primary)
- Any file using macros (documentation only)

**Objectives**:
1. Add comprehensive documentation to all macros
2. Add examples in doc comments
3. Consider splitting complex macros into simpler variants
4. Evaluate proc-macro conversion feasibility (report only)

**Success Criteria**:
- All macros have rustdoc comments
- Each macro has at least one usage example
- Macro error messages are clear

**Constraints**:
- DO NOT change macro signatures (breaking change)
- DO NOT convert to proc-macros (scope creep)
- Focus on documentation and clarity

---

### Agent 2: Error Handling Agent

**Scope**: Improve error context in `src/error.rs`

**Execution Phase**: 1 (Foundation)

**Files Modified**:
- `src/error.rs` (primary)

**Objectives**:
1. Eliminate fallthrough to generic `UpgradeError`
2. Add more specific error variants
3. Preserve error context through chain
4. Add request ID or correlation context

**Current Issue** (lines 81-119):
```rust
// Errors fall through to UpgradeError if no match
Error::Library(err) => wrap_error!(err,
    is_body -> BodyError,
    is_tls -> TlsError,
    // ... many more ...
    _ -> UpgradeError  // PROBLEM: catches unrelated errors
)
```

**Success Criteria**:
- No unrelated errors map to UpgradeError
- Error messages include source context
- Stack traces preserved where possible

**Constraints**:
- Maintain backward compatibility with existing exception types
- DO NOT change public API signatures

---

### Agent 3: HTTP/2 Validation Agent

**Scope**: Add builder validation for HTTP/2 settings

**Execution Phase**: 2 (Core)

**Files Modified**:
- `src/http2.rs` (primary)
- `src/client.rs` (builder validation)

**Objectives**:
1. Detect incompatible setting combinations
2. Add validation to builder `build()` method
3. Return clear error messages for invalid configs

**Invalid Combinations to Detect**:
- `http1_only = true` + any HTTP/2 settings
- `http2_only = true` + any HTTP/1 settings
- `max_frame_size` outside RFC limits (16KB-16MB)
- `initial_window_size` exceeding 2^31-1
- `max_header_list_size = 0` (invalid)

**Success Criteria**:
- Invalid configs fail at build time, not runtime
- Error messages explain what's wrong and how to fix
- All RFC 9113 limits enforced

**Constraints**:
- Validation errors should be new error type, not panic
- Must not break valid existing configurations

---

### Agent 4: Pool Metrics Agent

**Scope**: Add connection pool metrics and monitoring

**Execution Phase**: 2 (Core)

**Files Modified**:
- `src/client.rs` (primary)
- Potentially new `src/metrics.rs`

**Objectives**:
1. Expose pool statistics: active, idle, total connections
2. Add connection lifecycle callbacks (optional)
3. Track pool hit/miss rates
4. Enable metrics via feature flag

**Proposed API**:
```python
client = Client()
metrics = client.pool_metrics()
print(metrics.active_connections)
print(metrics.idle_connections)
print(metrics.total_requests)
print(metrics.pool_hit_rate)
```

**Success Criteria**:
- Metrics accessible without performance impact
- Thread-safe access to counters
- Optional feature flag for zero-cost when disabled

**Constraints**:
- DO NOT add external metrics dependencies (prometheus, etc.)
- Keep metrics lightweight (atomic counters only)
- Feature-gated to avoid overhead when not needed

---

### Agent 5: Streaming Error Agent

**Scope**: Improve error handling in streaming body operations

**Execution Phase**: 2 (Core)

**Files Modified**:
- `src/client/body/stream.rs` (primary)
- `src/error.rs` (add new error variants)

**Current Issue** (lines 33-49):
```rust
// Returns generic StopIteration without context
return Err(Error::StopIteration);
```

**Objectives**:
1. Add context to stream errors (bytes read, expected, etc.)
2. Differentiate between EOF, timeout, and actual errors
3. Enable partial data recovery when possible
4. Add `StreamError` variant with context

**Success Criteria**:
- Stream errors include bytes transferred
- Timeout vs EOF vs error clearly distinguished
- Partial reads can be recovered

**Constraints**:
- Must coordinate with Error Handling Agent on error.rs changes
- StopIteration behavior must remain for normal EOF

---

### Agent 6: WebSocket Test Agent

**Scope**: Create comprehensive WebSocket test suite

**Execution Phase**: 3 (Tests)

**Files Created**:
- `tests/websocket_test.py` (new)

**Files Read** (no modification):
- `src/client/resp/ws.rs`
- `src/client/resp/ws/cmd.rs`
- `src/client/resp/ws/msg.rs`

**Test Cases Required**:
1. Basic connection establishment
2. Text message send/receive
3. Binary message send/receive
4. Ping/pong handling
5. Close frame handling (normal, abnormal)
6. Connection timeout
7. Reconnection behavior
8. Large message handling
9. Message fragmentation
10. Concurrent send/receive

**Success Criteria**:
- 80%+ code coverage on ws.rs
- All happy paths tested
- Error paths tested (connection refused, timeout)
- No flaky tests

**Constraints**:
- Use local WebSocket echo server for testing
- Tests must be deterministic (no timing dependencies)
- Follow existing test patterns in `tests/`

---

### Agent 7: Test Coverage Agent

**Scope**: Add tests for HTTP/2, emulation, and error paths

**Execution Phase**: 3 (Tests)

**Files Created**:
- `tests/http2_test.py` (new)
- `tests/emulation_test.py` (new)
- `tests/error_test.py` (new)

**HTTP/2 Tests**:
- Settings configuration
- Priority handling
- Pseudo-header ordering
- Stream management

**Emulation Tests**:
- All 95+ browser profiles load correctly
- Random profile selection works
- Profile properties accessible

**Error Tests**:
- All error types raised correctly
- Error messages contain expected context
- Exception chaining works

**Success Criteria**:
- Each new test file has 10+ test cases
- All tests pass on first run (no flaky)
- Tests document expected behavior

**Constraints**:
- Coordinate with other agents on expected behaviors
- Use mocking where external servers needed
- Follow pytest best practices

---

### Agent 8: Unsafe Code Review Agent

**Scope**: Review and document unsafe blocks in `src/buffer.rs`

**Execution Phase**: 3 (Tests)

**Files Modified**:
- `src/buffer.rs` (primary - documentation and potential fixes)

**Unsafe Blocks to Review** (6 total):
1. `PyBytes_FromObject` FFI call (line ~38-44)
2. `PyBuffer_FillInfo` buffer protocol (line ~86-108)
3. Any pointer arithmetic
4. Memory allocation/deallocation
5. FFI boundary crossings
6. Thread safety assumptions

**Review Checklist**:
- [ ] Each unsafe block has safety comment explaining invariants
- [ ] No undefined behavior possible
- [ ] No data races possible
- [ ] Proper lifetime management
- [ ] Error handling doesn't leak resources

**Success Criteria**:
- All unsafe blocks documented with safety invariants
- Any potential issues flagged
- Recommendations for safer alternatives where possible

**Constraints**:
- DO NOT remove functionality
- Unsafe may be necessary - focus on documentation
- Flag issues for human review, don't auto-fix

---

## Code Reviewer Agent Specification

**Scope**: Monitor all agent changes and detect conflicts

**Execution**: After Phase 3 completes

**Inputs**:
- Git diff of all agent commits
- File ownership matrix
- Agent dependency graph

**Conflict Detection Strategy**:

### 1. Textual Conflicts
- Same file modified by multiple agents
- Same function/struct modified
- Same line ranges overlapping

### 2. Semantic Conflicts
- API signature changes affecting other code
- Type definition changes
- Import/export changes
- Error type additions affecting handlers

### 3. Behavioral Conflicts
- Test assumptions changed by implementation
- Error messages changed affecting test assertions
- Default values changed

### 4. Documentation Conflicts
- Multiple agents documenting same item differently
- Conflicting usage examples

**Output Format**:
```
## Conflict Report

### CONFLICT-001: src/error.rs
**Agents**: Error Handling Agent, Streaming Error Agent
**Type**: Semantic
**Severity**: HIGH
**Description**: Both agents add error variants to Error enum
**Recommendation**: Merge error variants, ensure no duplicate discriminants

### CONFLICT-002: src/client.rs
**Agents**: Pool Metrics Agent, HTTP/2 Validation Agent
**Type**: Textual
**Severity**: MEDIUM
**Description**: Both modify Client::new() builder section
**Recommendation**: Sequential application, metrics after validation
```

**Success Criteria**:
- All conflicts detected before merge
- Each conflict has clear resolution path
- No false positives (non-conflicts flagged)

---

## Reconciliation Phase

After Code Reviewer generates conflict report:

1. **Distribution**: Each affected agent receives relevant conflicts
2. **Resolution**: Agents propose resolution strategies
3. **Validation**: Orchestrator validates resolutions don't introduce new conflicts
4. **Integration**: Changes merged in dependency order
5. **Testing**: Full test suite run
6. **Documentation**: Final docs updated

---

## Execution Timeline

```
T+0:00  Phase 1 Start
        ├── Macro Refactoring Agent (parallel)
        └── Error Handling Agent (parallel)

T+1:00  Phase 1 Complete, Phase 2 Start
        ├── HTTP/2 Validation Agent (parallel)
        ├── Pool Metrics Agent (parallel)
        └── Streaming Error Agent (depends on Error Handling)

T+2:00  Phase 2 Complete, Phase 3 Start
        ├── WebSocket Test Agent (parallel)
        ├── Test Coverage Agent (parallel)
        └── Unsafe Code Review Agent (parallel)

T+3:00  Phase 3 Complete
        └── Code Reviewer Agent (sequential)

T+3:30  Conflict Report Generated
        └── Reconciliation Phase (all agents)

T+4:00  Final Integration
        └── Full test suite
        └── Documentation update
```

---

## Success Metrics

| Metric | Target |
|--------|--------|
| Test coverage increase | +30% |
| Error context preservation | 100% |
| Conflict resolution rate | 100% |
| Build passing | Yes |
| All tests passing | Yes |
| Documentation complete | Yes |

---

## Rollback Strategy

If integration fails:
1. Identify failing agent's changes
2. Revert that agent's commits
3. Re-run remaining agents
4. Re-run Code Reviewer
5. Attempt reconciliation without failed agent
6. Document issues for manual resolution
