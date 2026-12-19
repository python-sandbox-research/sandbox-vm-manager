import sys
import unittest

from build.guest.vm.docker.run import run


class DockerOutputTests(unittest.TestCase):
    def test_warnings_do_not_change_captured_artifact_ids(self) -> None:
        output = run(
            sys.executable,
            "-c",
            "import sys; print('warning', file=sys.stderr); print('artifact')",
            capture=True,
        )
        self.assertEqual(output, "artifact\n")
