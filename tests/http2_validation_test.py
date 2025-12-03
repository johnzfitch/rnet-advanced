"""
HTTP/2 Validation Tests

Tests for RFC 9113 compliance and logical conflict detection in HTTP/2 settings.
"""

import pytest
import rnet


class TestHttp2OptionsValidation:
    """Test HTTP/2 options validation at build time."""

    def test_max_frame_size_too_small(self):
        """Test that max_frame_size below 16384 is rejected."""
        with pytest.raises(rnet.Http2ValidationError, match=r"max_frame_size.*below minimum.*16384.*RFC 9113"):
            rnet.Http2Options(max_frame_size=8192)

    def test_max_frame_size_too_large(self):
        """Test that max_frame_size above 16777215 is rejected."""
        with pytest.raises(rnet.Http2ValidationError, match=r"max_frame_size.*exceeds maximum.*16777215.*RFC 9113"):
            rnet.Http2Options(max_frame_size=20000000)

    def test_max_frame_size_valid_min(self):
        """Test that max_frame_size of 16384 (minimum) is accepted."""
        opts = rnet.Http2Options(max_frame_size=16384)
        assert opts is not None

    def test_max_frame_size_valid_max(self):
        """Test that max_frame_size of 16777215 (maximum) is accepted."""
        opts = rnet.Http2Options(max_frame_size=16777215)
        assert opts is not None

    def test_max_frame_size_valid_mid(self):
        """Test that max_frame_size in valid range is accepted."""
        opts = rnet.Http2Options(max_frame_size=65536)
        assert opts is not None

    def test_initial_window_size_exceeds_max(self):
        """Test that initial_window_size above 2^31-1 is rejected."""
        with pytest.raises(rnet.Http2ValidationError, match=r"initial_window_size.*exceeds maximum.*2147483647.*RFC 9113"):
            rnet.Http2Options(initial_window_size=2147483648)

    def test_initial_window_size_valid_max(self):
        """Test that initial_window_size of 2147483647 (maximum) is accepted."""
        opts = rnet.Http2Options(initial_window_size=2147483647)
        assert opts is not None

    def test_initial_window_size_valid_zero(self):
        """Test that initial_window_size of 0 is accepted."""
        opts = rnet.Http2Options(initial_window_size=0)
        assert opts is not None

    def test_initial_connection_window_size_exceeds_max(self):
        """Test that initial_connection_window_size above 2^31-1 is rejected."""
        with pytest.raises(rnet.Http2ValidationError, match=r"initial_connection_window_size.*exceeds maximum.*2147483647.*RFC 9113"):
            rnet.Http2Options(initial_connection_window_size=2147483648)

    def test_initial_connection_window_size_valid_max(self):
        """Test that initial_connection_window_size of 2147483647 (maximum) is accepted."""
        opts = rnet.Http2Options(initial_connection_window_size=2147483647)
        assert opts is not None

    def test_max_header_list_size_zero(self):
        """Test that max_header_list_size of 0 is rejected."""
        with pytest.raises(rnet.Http2ValidationError, match=r"max_header_list_size cannot be 0.*RFC 9113"):
            rnet.Http2Options(max_header_list_size=0)

    def test_max_header_list_size_valid(self):
        """Test that positive max_header_list_size is accepted."""
        opts = rnet.Http2Options(max_header_list_size=8192)
        assert opts is not None

    def test_adaptive_window_with_fixed_initial_window_size(self):
        """Test that adaptive_window=True conflicts with initial_window_size."""
        with pytest.raises(rnet.Http2ValidationError, match=r"adaptive_window=true conflicts with.*window sizes"):
            rnet.Http2Options(adaptive_window=True, initial_window_size=65536)

    def test_adaptive_window_with_fixed_connection_window_size(self):
        """Test that adaptive_window=True conflicts with initial_connection_window_size."""
        with pytest.raises(rnet.Http2ValidationError, match=r"adaptive_window=true conflicts with.*window sizes"):
            rnet.Http2Options(adaptive_window=True, initial_connection_window_size=65536)

    def test_adaptive_window_with_both_fixed_windows(self):
        """Test that adaptive_window=True conflicts with both window sizes set."""
        with pytest.raises(rnet.Http2ValidationError, match=r"adaptive_window=true conflicts with.*window sizes"):
            rnet.Http2Options(
                adaptive_window=True,
                initial_window_size=65536,
                initial_connection_window_size=131072
            )

    def test_adaptive_window_alone(self):
        """Test that adaptive_window=True without fixed window sizes is accepted."""
        opts = rnet.Http2Options(adaptive_window=True)
        assert opts is not None

    def test_adaptive_window_false_with_fixed_windows(self):
        """Test that adaptive_window=False with fixed window sizes is accepted."""
        opts = rnet.Http2Options(
            adaptive_window=False,
            initial_window_size=65536,
            initial_connection_window_size=131072
        )
        assert opts is not None


class TestClientHttpVersionConflicts:
    """Test HTTP version conflict detection in Client builder."""

    def test_http1_only_with_http2_options(self):
        """Test that http1_only=True conflicts with http2_options."""
        with pytest.raises(rnet.Http2ValidationError, match=r"http1_only=true conflicts with http2_options"):
            rnet.Client(
                http1_only=True,
                http2_options=rnet.Http2Options()
            )

    def test_http2_only_with_http1_options(self):
        """Test that http2_only=True conflicts with http1_options."""
        with pytest.raises(rnet.Http2ValidationError, match=r"http2_only=true conflicts with http1_options"):
            rnet.Client(
                http2_only=True,
                http1_options=rnet.Http1Options()
            )

    def test_http1_only_and_http2_only_both_true(self):
        """Test that both http1_only and http2_only cannot be True."""
        with pytest.raises(rnet.Http2ValidationError, match=r"http1_only and http2_only cannot both be true"):
            rnet.Client(
                http1_only=True,
                http2_only=True
            )

    def test_http1_only_alone(self):
        """Test that http1_only=True alone is accepted."""
        client = rnet.Client(http1_only=True)
        assert client is not None

    def test_http2_only_alone(self):
        """Test that http2_only=True alone is accepted."""
        client = rnet.Client(http2_only=True)
        assert client is not None

    def test_http1_only_with_http1_options(self):
        """Test that http1_only=True with http1_options is accepted."""
        client = rnet.Client(
            http1_only=True,
            http1_options=rnet.Http1Options()
        )
        assert client is not None

    def test_http2_only_with_http2_options(self):
        """Test that http2_only=True with http2_options is accepted."""
        client = rnet.Client(
            http2_only=True,
            http2_options=rnet.Http2Options()
        )
        assert client is not None

    def test_both_options_without_exclusive_flags(self):
        """Test that both http1_options and http2_options can be set without exclusive flags."""
        client = rnet.Client(
            http1_options=rnet.Http1Options(),
            http2_options=rnet.Http2Options()
        )
        assert client is not None

    def test_default_client_creation(self):
        """Test that default client creation works without any options."""
        client = rnet.Client()
        assert client is not None


class TestCombinedValidation:
    """Test validation of combined HTTP/2 settings and client options."""

    def test_invalid_http2_options_in_client(self):
        """Test that invalid HTTP/2 options are caught when passed to Client."""
        with pytest.raises(rnet.Http2ValidationError, match=r"max_frame_size.*below minimum"):
            rnet.Client(
                http2_options=rnet.Http2Options(max_frame_size=1024)
            )

    def test_valid_complex_http2_config(self):
        """Test that complex valid HTTP/2 configuration is accepted."""
        client = rnet.Client(
            http2_only=True,
            http2_options=rnet.Http2Options(
                max_frame_size=32768,
                initial_window_size=1048576,
                max_header_list_size=16384,
                adaptive_window=False
            )
        )
        assert client is not None

    def test_error_messages_are_actionable(self):
        """Test that error messages provide clear guidance for fixing the issue."""
        try:
            rnet.Http2Options(max_frame_size=1024)
            assert False, "Should have raised Http2ValidationError"
        except rnet.Http2ValidationError as e:
            error_msg = str(e)
            # Check that error message contains the problematic value
            assert "1024" in error_msg
            # Check that error message mentions the valid range
            assert "16384" in error_msg
            # Check that error message references RFC
            assert "RFC 9113" in error_msg
            # Check that error message suggests how to fix it
            assert "Set max_frame_size to at least 16384" in error_msg


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
