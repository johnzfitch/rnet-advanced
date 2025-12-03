// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::os::raw::c_int;

use bytes::Bytes;
use pyo3::{ffi, prelude::*};
use wreq::header::{HeaderName, HeaderValue};

/// [`PyBuffer`] enables zero-copy conversion of Rust [`Bytes`] to Python bytes.
pub struct PyBuffer(BufferView);

#[pyclass(frozen)]
struct BufferView(Bytes);

// ===== PyBuffer =====

impl<'a> IntoPyObject<'a> for PyBuffer {
    type Target = PyAny;
    type Output = Bound<'a, Self::Target>;
    type Error = PyErr;

    #[inline(always)]
    fn into_pyobject(self, py: Python<'a>) -> Result<Self::Output, Self::Error> {
        let buffer = self.0.into_pyobject(py)?;
        #[allow(unsafe_code)]
        // SAFETY: This FFI call to PyBytes_FromObject is safe because:
        // - The buffer pointer is obtained from into_pyobject() which returns a valid Bound object
        // - buffer.as_ptr() returns a valid, non-null PyObject pointer with correct reference count
        // - PyBytes_FromObject is called with a valid Python object that implements the buffer protocol
        // - The returned pointer is immediately wrapped in from_owned_ptr_or_err which:
        //   * Takes ownership of the returned PyObject
        //   * Handles null pointer (error) case by converting to PyErr
        //   * Ensures proper reference counting through Bound lifetime
        // - The GIL is held for the entire operation via the py: Python<'a> parameter
        unsafe {
            Bound::from_owned_ptr_or_err(py, ffi::PyBytes_FromObject(buffer.as_ptr()))
        }
    }
}

impl From<Vec<u8>> for PyBuffer {
    #[inline]
    fn from(value: Vec<u8>) -> Self {
        Self::from(Bytes::from(value))
    }
}

impl From<&Bytes> for PyBuffer {
    #[inline]
    fn from(value: &Bytes) -> Self {
        Self::from(value.clone())
    }
}

impl From<Bytes> for PyBuffer {
    #[inline]
    fn from(value: Bytes) -> Self {
        PyBuffer(BufferView(value))
    }
}

impl From<HeaderName> for PyBuffer {
    #[inline]
    fn from(value: HeaderName) -> Self {
        Self::from(Bytes::from_owner(value))
    }
}

impl From<HeaderValue> for PyBuffer {
    #[inline]
    fn from(value: HeaderValue) -> Self {
        Self::from(Bytes::from_owner(value))
    }
}

// ===== BufferView =====

#[pymethods]
impl BufferView {
    #[allow(unsafe_code)]
    // SAFETY: This implements the Python buffer protocol for zero-copy data access.
    // The entire function is marked unsafe as required by Python's C API contract.
    // Safety invariants are documented on the inner unsafe block below.
    unsafe fn __getbuffer__(
        slf: PyRef<Self>,
        view: *mut ffi::Py_buffer,
        flags: c_int,
    ) -> PyResult<()> {
        let bytes = &slf.0;
        // SAFETY: This FFI call to PyBuffer_FillInfo is safe because:
        // - view: Valid mutable pointer provided by Python's buffer protocol machinery
        // - slf.as_ptr(): Valid PyObject pointer from PyRef, cast to *mut for C API compatibility
        // - bytes.as_ptr(): Valid pointer to Bytes data, cast to *mut despite being read-only
        //   * The readonly flag (1) tells Python not to modify the buffer
        //   * Bytes guarantees the data remains valid for the lifetime of slf
        // - bytes.len(): Accurate length of the buffer, fits in isize on all platforms
        // - readonly=1: Marks buffer as read-only, preventing Python from writing
        // - flags: Validated by PyBuffer_FillInfo, which returns -1 on invalid flags
        //
        // Lifetime safety:
        // - The buffer data (slf.0) is owned by the Python object (slf)
        // - Python's buffer protocol ensures the PyRef keeps the object alive
        // - When Python calls __releasebuffer__, the borrow is released
        // - Bytes uses Arc internally, so the data won't be freed until all refs are dropped
        //
        // Potential issues:
        // - None identified. The readonly flag prevents mutation.
        // - Bytes guarantees stable pointers even when cloned (Arc-based).
        let ret = unsafe {
            ffi::PyBuffer_FillInfo(
                view,
                slf.as_ptr() as *mut _,
                bytes.as_ptr() as *mut _,
                bytes.len() as _,
                1,
                flags,
            )
        };
        if ret == -1 {
            return Err(PyErr::fetch(slf.py()));
        }
        Ok(())
    }
}
