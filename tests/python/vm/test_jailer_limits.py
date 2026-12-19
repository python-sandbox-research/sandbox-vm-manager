import unittest
from unittest.mock import patch

from build.guest.vm.config.read_limit import read_limit
from build.guest.vm.constants import ROOT
from build.launcher.install import install


class JailerLimitTests(unittest.TestCase):
    def test_invalid_limits_are_rejected(self) -> None:
        for value in ("", "0", "-1", "4K", "1.5", str(2**64), "12\n34"):
            with (
                self.subTest(value=value),
                self.assertRaisesRegex(ValueError, "JAILER_MAX_FDS"),
            ):
                read_limit({"JAILER_MAX_FDS": value}, "JAILER_MAX_FDS")

    def test_installer_passes_both_overrides_to_the_launcher(self) -> None:
        settings = (ROOT / ".env").read_text()
        settings += "\nJAILER_MAX_FDS=96\nJAILER_MAX_FILE_SIZE_BYTES=8192\n"
        with (
            patch("build.guest.vm.config.load_config.run", return_value=settings),
            patch("build.launcher.install.check_firecracker"),
            patch("build.launcher.install.volume_path", return_value="/vm-data"),
            patch("build.launcher.install.run") as run,
        ):
            install(("sudo",))
        unit = next(
            call.kwargs["input_text"]
            for call in run.call_args_list
            if call.args[-1] == "/run/systemd/system/sandbox-vm@.service"
        )
        self.assertIn("Environment=JAILER_MAX_FDS=96\n", unit)
        self.assertIn("Environment=JAILER_MAX_FILE_SIZE_BYTES=8192\n", unit)
