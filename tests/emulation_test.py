"""
Test suite for browser emulation profiles.

This module tests all emulation profiles to ensure they:
1. Load correctly without errors
2. Can be used to create working HTTP clients
3. Support random profile selection
4. Work with EmulationOption configuration
"""

import pytest
import rnet
from rnet import Client, Emulation, EmulationOS, EmulationOption


class TestChromeProfiles:
    """Test Chrome browser emulation profiles (versions 100-142)."""

    @pytest.mark.parametrize(
        "version",
        [
            100, 101, 104, 105, 106, 107, 108, 109, 110, 114, 116, 117, 118, 119,
            120, 123, 124, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136,
            137, 138, 139, 140, 141, 142
        ],
    )
    def test_chrome_profile_loads(self, version):
        """Test that each Chrome version profile can be loaded."""
        profile_name = f"Chrome{version}"
        assert hasattr(Emulation, profile_name), f"Chrome{version} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "version",
        [
            100, 101, 104, 105, 106, 107, 108, 109, 110, 114, 116, 117, 118, 119,
            120, 123, 124, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136,
            137, 138, 139, 140, 141, 142
        ],
    )
    def test_chrome_profile_creates_client(self, version):
        """Test that each Chrome profile can create a working client."""
        profile_name = f"Chrome{version}"
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None

    def test_chrome_profile_with_emulation_option(self):
        """Test Chrome profile with EmulationOption configuration."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            emulation_os=EmulationOS.Windows,
            skip_http2=False,
            skip_headers=False
        )
        client = Client(emulation=option)
        assert client is not None


class TestFirefoxProfiles:
    """Test Firefox browser emulation profiles."""

    @pytest.mark.parametrize(
        "profile_name",
        [
            "Firefox109", "Firefox117", "Firefox128", "Firefox133", "Firefox135",
            "FirefoxPrivate135", "FirefoxAndroid135", "Firefox136", "FirefoxPrivate136",
            "Firefox139", "Firefox142", "Firefox143"
        ],
    )
    def test_firefox_profile_loads(self, profile_name):
        """Test that each Firefox profile can be loaded."""
        assert hasattr(Emulation, profile_name), f"{profile_name} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "profile_name",
        [
            "Firefox109", "Firefox117", "Firefox128", "Firefox133", "Firefox135",
            "FirefoxPrivate135", "FirefoxAndroid135", "Firefox136", "FirefoxPrivate136",
            "Firefox139", "Firefox142", "Firefox143"
        ],
    )
    def test_firefox_profile_creates_client(self, profile_name):
        """Test that each Firefox profile can create a working client."""
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None

    def test_firefox_private_browsing_profiles(self):
        """Test Firefox private browsing profiles."""
        private_profiles = ["FirefoxPrivate135", "FirefoxPrivate136"]
        for profile_name in private_profiles:
            profile = getattr(Emulation, profile_name)
            client = Client(emulation=profile)
            assert client is not None

    def test_firefox_android_profile(self):
        """Test Firefox Android profile."""
        profile = Emulation.FirefoxAndroid135
        client = Client(emulation=profile)
        assert client is not None


class TestSafariProfiles:
    """Test Safari browser emulation profiles (macOS and iOS variants)."""

    @pytest.mark.parametrize(
        "profile_name",
        [
            # iOS Safari
            "SafariIos17_2", "SafariIos17_4_1", "SafariIos16_5", "SafariIos18_1_1",
            "SafariIos26",
            # Desktop Safari
            "Safari15_3", "Safari15_5", "Safari15_6_1", "Safari16", "Safari16_5",
            "Safari17_0", "Safari17_2_1", "Safari17_4_1", "Safari17_5", "Safari18",
            "Safari18_2", "Safari18_3", "Safari18_3_1", "Safari18_5", "Safari26",
            # iPad Safari
            "SafariIPad18", "SafariIPad26"
        ],
    )
    def test_safari_profile_loads(self, profile_name):
        """Test that each Safari profile can be loaded."""
        assert hasattr(Emulation, profile_name), f"{profile_name} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "profile_name",
        [
            # iOS Safari
            "SafariIos17_2", "SafariIos17_4_1", "SafariIos16_5", "SafariIos18_1_1",
            "SafariIos26",
            # Desktop Safari
            "Safari15_3", "Safari15_5", "Safari15_6_1", "Safari16", "Safari16_5",
            "Safari17_0", "Safari17_2_1", "Safari17_4_1", "Safari17_5", "Safari18",
            "Safari18_2", "Safari18_3", "Safari18_3_1", "Safari18_5", "Safari26",
            # iPad Safari
            "SafariIPad18", "SafariIPad26"
        ],
    )
    def test_safari_profile_creates_client(self, profile_name):
        """Test that each Safari profile can create a working client."""
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None

    def test_safari_ios_profiles(self):
        """Test Safari iOS-specific profiles."""
        ios_profiles = [
            "SafariIos17_2", "SafariIos17_4_1", "SafariIos16_5",
            "SafariIos18_1_1", "SafariIos26"
        ]
        for profile_name in ios_profiles:
            profile = getattr(Emulation, profile_name)
            client = Client(emulation=profile)
            assert client is not None

    def test_safari_ipad_profiles(self):
        """Test Safari iPad-specific profiles."""
        ipad_profiles = ["SafariIPad18", "SafariIPad26"]
        for profile_name in ipad_profiles:
            profile = getattr(Emulation, profile_name)
            client = Client(emulation=profile)
            assert client is not None


class TestEdgeProfiles:
    """Test Microsoft Edge browser emulation profiles."""

    @pytest.mark.parametrize(
        "version",
        [101, 122, 127, 131, 134],
    )
    def test_edge_profile_loads(self, version):
        """Test that each Edge version profile can be loaded."""
        profile_name = f"Edge{version}"
        assert hasattr(Emulation, profile_name), f"Edge{version} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "version",
        [101, 122, 127, 131, 134],
    )
    def test_edge_profile_creates_client(self, version):
        """Test that each Edge profile can create a working client."""
        profile_name = f"Edge{version}"
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None


class TestOperaProfiles:
    """Test Opera browser emulation profiles."""

    @pytest.mark.parametrize(
        "version",
        [116, 117, 118, 119],
    )
    def test_opera_profile_loads(self, version):
        """Test that each Opera version profile can be loaded."""
        profile_name = f"Opera{version}"
        assert hasattr(Emulation, profile_name), f"Opera{version} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "version",
        [116, 117, 118, 119],
    )
    def test_opera_profile_creates_client(self, version):
        """Test that each Opera profile can create a working client."""
        profile_name = f"Opera{version}"
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None


class TestOkHttpProfiles:
    """Test OkHttp client emulation profiles."""

    @pytest.mark.parametrize(
        "profile_name",
        [
            "OkHttp3_9", "OkHttp3_11", "OkHttp3_13", "OkHttp3_14",
            "OkHttp4_9", "OkHttp4_10", "OkHttp4_12", "OkHttp5"
        ],
    )
    def test_okhttp_profile_loads(self, profile_name):
        """Test that each OkHttp profile can be loaded."""
        assert hasattr(Emulation, profile_name), f"{profile_name} profile not found"

        profile = getattr(Emulation, profile_name)
        assert profile is not None
        assert isinstance(profile, Emulation)

    @pytest.mark.parametrize(
        "profile_name",
        [
            "OkHttp3_9", "OkHttp3_11", "OkHttp3_13", "OkHttp3_14",
            "OkHttp4_9", "OkHttp4_10", "OkHttp4_12", "OkHttp5"
        ],
    )
    def test_okhttp_profile_creates_client(self, profile_name):
        """Test that each OkHttp profile can create a working client."""
        profile = getattr(Emulation, profile_name)

        client = Client(emulation=profile)
        assert client is not None


class TestRandomEmulation:
    """Test random emulation profile selection."""

    def test_random_emulation_returns_valid_profile(self):
        """Test that random() returns a valid EmulationOption."""
        option = EmulationOption.random()
        assert option is not None
        assert isinstance(option, EmulationOption)

    def test_random_emulation_creates_client(self):
        """Test that random emulation can create a working client."""
        option = EmulationOption.random()
        client = Client(emulation=option)
        assert client is not None

    def test_multiple_random_calls(self):
        """Test multiple random() calls (probabilistic test for variety)."""
        # Call random() multiple times to verify it doesn't crash
        # and can produce different profiles (probabilistic)
        options = [EmulationOption.random() for _ in range(10)]

        # All should be valid EmulationOption instances
        assert all(isinstance(opt, EmulationOption) for opt in options)

        # All should be able to create clients
        for option in options:
            client = Client(emulation=option)
            assert client is not None


class TestEmulationOS:
    """Test EmulationOS enum and combinations with emulation profiles."""

    @pytest.mark.parametrize(
        "os_type",
        ["Windows", "MacOS", "Linux", "Android", "IOS"],
    )
    def test_emulation_os_enum_values(self, os_type):
        """Test that all EmulationOS values are accessible."""
        assert hasattr(EmulationOS, os_type), f"EmulationOS.{os_type} not found"

        os_value = getattr(EmulationOS, os_type)
        assert os_value is not None
        assert isinstance(os_value, EmulationOS)

    @pytest.mark.parametrize(
        "browser,os_type",
        [
            (Emulation.Chrome137, EmulationOS.Windows),
            (Emulation.Chrome137, EmulationOS.MacOS),
            (Emulation.Chrome137, EmulationOS.Linux),
            (Emulation.Firefox135, EmulationOS.Windows),
            (Emulation.Firefox135, EmulationOS.MacOS),
            (Emulation.Firefox135, EmulationOS.Linux),
            (Emulation.Safari18, EmulationOS.MacOS),
            (Emulation.SafariIos18_1_1, EmulationOS.IOS),
            (Emulation.FirefoxAndroid135, EmulationOS.Android),
        ],
    )
    def test_browser_os_combinations(self, browser, os_type):
        """Test valid browser and OS combinations."""
        option = EmulationOption(emulation=browser, emulation_os=os_type)
        client = Client(emulation=option)
        assert client is not None


class TestEmulationOption:
    """Test EmulationOption configuration class."""

    def test_emulation_option_basic_creation(self):
        """Test basic EmulationOption creation with only emulation parameter."""
        option = EmulationOption(emulation=Emulation.Chrome137)
        assert option is not None
        assert isinstance(option, EmulationOption)

    def test_emulation_option_with_os(self):
        """Test EmulationOption with operating system specified."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            emulation_os=EmulationOS.Windows
        )
        assert option is not None
        client = Client(emulation=option)
        assert client is not None

    def test_emulation_option_skip_http2(self):
        """Test EmulationOption with skip_http2 flag."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            skip_http2=True
        )
        assert option is not None
        client = Client(emulation=option)
        assert client is not None

    def test_emulation_option_skip_headers(self):
        """Test EmulationOption with skip_headers flag."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            skip_headers=True
        )
        assert option is not None
        client = Client(emulation=option)
        assert client is not None

    def test_emulation_option_all_parameters(self):
        """Test EmulationOption with all parameters specified."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            emulation_os=EmulationOS.Windows,
            skip_http2=False,
            skip_headers=False
        )
        assert option is not None
        client = Client(emulation=option)
        assert client is not None

    @pytest.mark.parametrize(
        "skip_http2,skip_headers",
        [
            (True, False),
            (False, True),
            (True, True),
            (False, False),
        ],
    )
    def test_emulation_option_flag_combinations(self, skip_http2, skip_headers):
        """Test different combinations of skip flags."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            skip_http2=skip_http2,
            skip_headers=skip_headers
        )
        client = Client(emulation=option)
        assert client is not None


class TestEmulationEdgeCases:
    """Test edge cases and special scenarios for emulation."""

    def test_emulation_with_none_os(self):
        """Test EmulationOption with explicitly None OS (should use default)."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            emulation_os=None
        )
        client = Client(emulation=option)
        assert client is not None

    def test_emulation_with_none_flags(self):
        """Test EmulationOption with explicitly None flags (should use defaults)."""
        option = EmulationOption(
            emulation=Emulation.Chrome137,
            skip_http2=None,
            skip_headers=None
        )
        client = Client(emulation=option)
        assert client is not None

    def test_multiple_clients_same_profile(self):
        """Test creating multiple clients with the same profile."""
        profile = Emulation.Chrome137

        client1 = Client(emulation=profile)
        client2 = Client(emulation=profile)
        client3 = Client(emulation=profile)

        assert client1 is not None
        assert client2 is not None
        assert client3 is not None
        # Clients should be distinct instances
        assert client1 is not client2
        assert client2 is not client3

    def test_multiple_clients_different_profiles(self):
        """Test creating multiple clients with different profiles."""
        client_chrome = Client(emulation=Emulation.Chrome137)
        client_firefox = Client(emulation=Emulation.Firefox135)
        client_safari = Client(emulation=Emulation.Safari18)

        assert client_chrome is not None
        assert client_firefox is not None
        assert client_safari is not None
