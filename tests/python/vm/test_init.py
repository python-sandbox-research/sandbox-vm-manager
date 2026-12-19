import io
import subprocess
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch

from build.guest.init.main import BUSYBOX, main


class InitTests(unittest.TestCase):
    def test_devtmpfs_is_mounted_only_when_missing(self) -> None:
        for mounts, should_mount in [
            ("devtmpfs /dev devtmpfs rw 0 0\n", False),
            ("", True),
        ]:
            with (
                self.subTest(mounts=mounts),
                patch("build.guest.init.main.Path.read_text", return_value=mounts),
                patch("build.guest.init.main.subprocess.run") as run,
                patch("build.guest.init.main.os.execv") as reboot,
            ):
                main()
                self.assertEqual(
                    any("devtmpfs" in call.args[0] for call in run.call_args_list),
                    should_mount,
                )
                reboot.assert_called_once_with(BUSYBOX, [BUSYBOX, "reboot", "-f"])

    def test_boot_failure_is_reported_before_reboot(self) -> None:
        output = io.StringIO()
        with (
            patch(
                "build.guest.init.main.subprocess.run",
                side_effect=subprocess.CalledProcessError(1, ["mount"]),
            ),
            patch("build.guest.init.main.os.execv") as reboot,
            redirect_stdout(output),
            redirect_stderr(io.StringIO()),
        ):
            main()
        self.assertIn("PYTHON_SANDBOX_FAILED", output.getvalue())
        reboot.assert_called_once_with(BUSYBOX, [BUSYBOX, "reboot", "-f"])
