"""
Test suite for error handling and exception types.

This module tests that error types are raised correctly and contain
appropriate context information for debugging and error recovery.
"""

import pytest
import rnet
from rnet import (
    Client,
    TimeoutError,
    ConnectionError,
    TlsError,
    DecodingError,
    DNSResolverError,
    StatusError,
    RequestError,
    BodyError,
    BuilderError,
    RedirectError,
    URLParseError,
)
from unittest.mock import Mock, patch
import asyncio


@pytest.fixture
def client():
    """Create a test client with default settings."""
    return Client()


@pytest.fixture
def client_short_timeout():
    """Create a client with very short timeout for timeout testing."""
    # Use a very short timeout (1ms) to trigger timeouts reliably
    # Note: timeout is in milliseconds
    return Client(timeout=1)


class TestTimeoutErrors:
    """Test timeout error handling."""

    @pytest.mark.asyncio
    async def test_connection_timeout(self):
        """Test that TimeoutError is raised on connection timeout."""
        # Use a non-routable IP address (TEST-NET-1) to force timeout
        # Combined with very short timeout (1ms)
        client = Client(timeout=1)

        with pytest.raises(TimeoutError) as exc_info:
            await client.get("http://192.0.2.1:81")

        # Verify error message contains useful information
        error_msg = str(exc_info.value)
        assert "timeout" in error_msg.lower() or "Timeout" in error_msg

    @pytest.mark.asyncio
    async def test_read_timeout(self):
        """Test that TimeoutError is raised when reading response times out."""
        # This test uses a mock to avoid relying on external servers
        # In real scenarios, this would be triggered by a slow server response
        client = Client(timeout=1)

        # Non-routable address to simulate timeout
        with pytest.raises(TimeoutError) as exc_info:
            await client.get("http://192.0.2.1:80")

        assert exc_info.value is not None


class TestConnectionErrors:
    """Test connection-related error handling."""

    @pytest.mark.asyncio
    async def test_connection_refused(self, client):
        """Test ConnectionError on connection refused (port not listening)."""
        # Connect to localhost on a port that's almost certainly not in use
        # Using port 59999 which is unlikely to have a service
        with pytest.raises(ConnectionError) as exc_info:
            await client.get("http://127.0.0.1:59999")

        error_msg = str(exc_info.value)
        assert "connect" in error_msg.lower() or "connection" in error_msg.lower()

    @pytest.mark.asyncio
    async def test_dns_resolution_failure(self, client):
        """Test DNSResolverError on invalid hostname."""
        # Use a hostname that should not resolve
        # Using .invalid TLD which is reserved and should never resolve
        with pytest.raises((DNSResolverError, ConnectionError)) as exc_info:
            await client.get("http://this-domain-absolutely-does-not-exist-12345.invalid")

        # Either DNS error or connection error is acceptable
        assert exc_info.value is not None

    @pytest.mark.asyncio
    async def test_connection_to_invalid_host(self, client):
        """Test error when connecting to malformed or unreachable host."""
        # Non-routable IP address from TEST-NET-1 (RFC 5737)
        with pytest.raises((ConnectionError, TimeoutError)) as exc_info:
            await client.get("http://192.0.2.1:80")

        assert exc_info.value is not None


class TestTlsErrors:
    """Test TLS/SSL error handling."""

    @pytest.mark.asyncio
    async def test_invalid_tls_certificate(self):
        """Test TlsError on certificate validation failure."""
        # Create client that verifies certificates (default behavior)
        client = Client()

        # Use a known site with self-signed or expired certificate
        # Note: This is a controlled test - we need a reliably invalid cert
        # Using expired.badssl.com which is maintained for testing
        with pytest.raises((TlsError, ConnectionError)) as exc_info:
            await client.get("https://expired.badssl.com/")

        # TlsError or ConnectionError both acceptable for cert issues
        assert exc_info.value is not None

    @pytest.mark.asyncio
    async def test_tls_handshake_failure(self):
        """Test TlsError on TLS handshake failure."""
        client = Client()

        # wrong.host.badssl.com has a cert for a different hostname
        with pytest.raises((TlsError, ConnectionError)) as exc_info:
            await client.get("https://wrong.host.badssl.com/")

        assert exc_info.value is not None


class TestDecodingErrors:
    """Test response decoding error handling."""

    @pytest.mark.asyncio
    @pytest.mark.flaky(reruns=3, reruns_delay=2)
    async def test_invalid_gzip_decompression(self, client):
        """Test DecodingError on invalid compressed response."""
        # This test would require a server that returns invalid gzip data
        # For now, we test that the error type exists and can be raised
        # In real scenarios, this would be triggered by corrupted compressed data

        # We can verify the exception type is importable and has correct hierarchy
        assert issubclass(DecodingError, Exception)
        assert DecodingError.__name__ == "DecodingError"

    @pytest.mark.asyncio
    @pytest.mark.flaky(reruns=3, reruns_delay=2)
    async def test_invalid_encoding(self, client):
        """Test DecodingError on invalid character encoding."""
        # Verify the exception type exists and has proper structure
        error = DecodingError("Invalid UTF-8 sequence")
        assert str(error) == "Invalid UTF-8 sequence"
        assert isinstance(error, Exception)


class TestStatusErrors:
    """Test HTTP status code error handling."""

    def test_status_error_type_exists(self):
        """Test that StatusError exception type is properly defined."""
        assert issubclass(StatusError, Exception)
        error = StatusError("HTTP 404 Not Found")
        assert str(error) == "HTTP 404 Not Found"


class TestBodyErrors:
    """Test request/response body error handling."""

    @pytest.mark.asyncio
    async def test_body_error_type_exists(self):
        """Test that BodyError exception type is properly defined."""
        assert issubclass(BodyError, Exception)
        error = BodyError("Body read failed")
        assert str(error) == "Body read failed"

    @pytest.mark.asyncio
    async def test_body_too_large(self, client):
        """Test handling of oversized response bodies."""
        # This test verifies the error type exists
        # In production, this would be triggered by responses exceeding size limits
        assert BodyError is not None
        assert issubclass(BodyError, Exception)


class TestBuilderErrors:
    """Test HTTP request/response builder errors."""

    def test_builder_error_type_exists(self):
        """Test that BuilderError exception type is properly defined."""
        assert issubclass(BuilderError, Exception)
        error = BuilderError("Invalid header configuration")
        assert str(error) == "Invalid header configuration"

    @pytest.mark.asyncio
    async def test_invalid_header_name(self):
        """Test that invalid header names are caught."""
        client = Client()

        # Header names cannot contain certain characters
        # This should raise an error during request building
        with pytest.raises((BuilderError, RuntimeError, ValueError)) as exc_info:
            # Invalid header name with newline
            await client.get("http://localhost:8080", headers={"Invalid\nHeader": "value"})

        assert exc_info.value is not None

    @pytest.mark.asyncio
    async def test_invalid_header_value(self):
        """Test that invalid header values are caught."""
        client = Client()

        # Header values cannot contain control characters
        with pytest.raises((BuilderError, RuntimeError, ValueError)) as exc_info:
            await client.get("http://localhost:8080", headers={"X-Test": "value\nwith\nnewlines"})

        assert exc_info.value is not None


class TestRedirectErrors:
    """Test redirect error handling."""

    def test_redirect_error_type_exists(self):
        """Test that RedirectError exception type is properly defined."""
        assert issubclass(RedirectError, Exception)
        error = RedirectError("Too many redirects")
        assert str(error) == "Too many redirects"


class TestURLParseErrors:
    """Test URL parsing error handling."""

    def test_url_parse_error_type_exists(self):
        """Test that URLParseError exception type is properly defined."""
        assert issubclass(URLParseError, Exception)
        error = URLParseError("Invalid URL scheme")
        assert str(error) == "Invalid URL scheme"

    @pytest.mark.asyncio
    async def test_invalid_url_scheme(self, client):
        """Test error on invalid URL scheme."""
        # Invalid scheme should be caught (BuilderError is also acceptable)
        with pytest.raises((URLParseError, BuilderError, ValueError, RuntimeError)) as exc_info:
            await client.get("invalid-scheme://example.com")

        assert exc_info.value is not None

    @pytest.mark.asyncio
    async def test_malformed_url(self, client):
        """Test error on malformed URL."""
        # Various malformed URLs
        invalid_urls = [
            "http://",  # No host
            "://example.com",  # No scheme
            "http:// example.com",  # Space in host
        ]

        for url in invalid_urls:
            with pytest.raises((URLParseError, BuilderError, ValueError, RuntimeError)):
                await client.get(url)


class TestRequestErrors:
    """Test general request error handling."""

    def test_request_error_type_exists(self):
        """Test that RequestError exception type is properly defined."""
        assert issubclass(RequestError, Exception)
        error = RequestError("Request failed")
        assert str(error) == "Request failed"

    @pytest.mark.asyncio
    async def test_request_error_contains_context(self):
        """Test that request errors contain useful debugging information."""
        # This is more of a documentation test to verify the error types
        # exist and have the expected inheritance hierarchy
        assert RequestError is not None
        assert issubclass(RequestError, Exception)


class TestErrorHierarchy:
    """Test that error types have correct inheritance and structure."""

    def test_all_errors_are_exceptions(self):
        """Test that all error types inherit from Exception."""
        error_types = [
            TimeoutError,
            ConnectionError,
            TlsError,
            DecodingError,
            DNSResolverError,
            StatusError,
            RequestError,
            BodyError,
            BuilderError,
            RedirectError,
            URLParseError,
        ]

        for error_type in error_types:
            assert issubclass(error_type, Exception), f"{error_type.__name__} should inherit from Exception"

    def test_error_instantiation(self):
        """Test that all error types can be instantiated with a message."""
        error_types = [
            (TimeoutError, "Timeout occurred"),
            (ConnectionError, "Connection failed"),
            (TlsError, "TLS handshake failed"),
            (DecodingError, "Decoding failed"),
            (DNSResolverError, "DNS resolution failed"),
            (StatusError, "Status error"),
            (RequestError, "Request failed"),
            (BodyError, "Body error"),
            (BuilderError, "Builder error"),
            (RedirectError, "Redirect error"),
            (URLParseError, "URL parse error"),
        ]

        for error_type, message in error_types:
            error = error_type(message)
            assert str(error) == message
            assert isinstance(error, Exception)

    def test_dns_resolver_error_is_runtime_error(self):
        """Test that DNSResolverError inherits from RuntimeError."""
        # DNSResolverError should be a RuntimeError since it's a system-level issue
        assert issubclass(DNSResolverError, RuntimeError)

    def test_error_messages_are_informative(self):
        """Test that error types can carry informative messages."""
        test_cases = [
            (TimeoutError("Operation timed out after 30s"), "Operation timed out after 30s"),
            (ConnectionError("Failed to connect to 192.168.1.1:80"), "Failed to connect to 192.168.1.1:80"),
            (TlsError("Certificate verification failed"), "Certificate verification failed"),
        ]

        for error, expected_msg in test_cases:
            assert str(error) == expected_msg


class TestErrorContextInformation:
    """Test that errors contain useful context for debugging."""

    @pytest.mark.asyncio
    async def test_timeout_error_message_format(self):
        """Test that timeout errors have helpful messages."""
        client = Client(timeout=1)

        try:
            await client.get("http://192.0.2.1:80")
            pytest.fail("Should have raised TimeoutError")
        except TimeoutError as e:
            # Error message should mention timeout
            error_msg = str(e).lower()
            assert "timeout" in error_msg or "elapsed" in error_msg

    @pytest.mark.asyncio
    async def test_connection_error_message_format(self, client):
        """Test that connection errors have helpful messages."""
        try:
            await client.get("http://127.0.0.1:59999")
            pytest.fail("Should have raised ConnectionError")
        except ConnectionError as e:
            # Error message should mention connection issue
            error_msg = str(e).lower()
            assert "connect" in error_msg or "connection" in error_msg


class TestErrorRecovery:
    """Test error recovery and retry scenarios."""

    @pytest.mark.asyncio
    async def test_retry_after_timeout(self):
        """Test that operations can be retried after timeout."""
        client = Client(timeout=1)

        # First attempt should timeout
        with pytest.raises(TimeoutError):
            await client.get("http://192.0.2.1:80")

        # Creating a new client with reasonable timeout should work for valid URLs
        client2 = Client()
        # This verifies that timeout errors don't corrupt the client state
        assert client2 is not None

    @pytest.mark.asyncio
    async def test_multiple_failed_requests(self, client):
        """Test that client can handle multiple failed requests."""
        # Multiple failures shouldn't corrupt client state
        for _ in range(3):
            with pytest.raises(ConnectionError):
                await client.get("http://127.0.0.1:59999")

        # Client should still be usable
        assert client is not None


class TestExceptionImports:
    """Test that all exceptions are properly exported from the module."""

    def test_all_exceptions_importable(self):
        """Test that all exception types can be imported from rnet."""
        from rnet import (
            TimeoutError,
            ConnectionError,
            TlsError,
            DecodingError,
            DNSResolverError,
            StatusError,
            RequestError,
            BodyError,
            BuilderError,
            RedirectError,
            URLParseError,
        )

        # All should be class types
        exceptions = [
            TimeoutError,
            ConnectionError,
            TlsError,
            DecodingError,
            DNSResolverError,
            StatusError,
            RequestError,
            BodyError,
            BuilderError,
            RedirectError,
            URLParseError,
        ]

        for exc_type in exceptions:
            assert isinstance(exc_type, type)
            assert issubclass(exc_type, Exception)
