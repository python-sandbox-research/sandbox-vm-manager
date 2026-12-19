import json
import os
import time
import unittest
import uuid
from urllib.request import Request, urlopen

PYTHON_VERSIONS = ("3.11", "3.12", "3.13", "3.14", "3.15")


@unittest.skipUnless(os.getenv("SANDBOX_API_URL"), "requires running Compose with KVM")
class ExecutionTests(unittest.TestCase):
    def setUp(self) -> None:
        self.endpoint = os.environ["SANDBOX_API_URL"] + "/executions"
        self.session = str(uuid.uuid4())

    def execute(self, code: str, version: str = "3.13") -> dict[str, object]:
        data = json.dumps(
            {
                "session_id": self.session,
                "language": "python",
                "version": version,
                "code": code,
            }
        ).encode()
        request = Request(self.endpoint, data, {"Content-Type": "application/json"})
        with urlopen(request, timeout=5) as response:
            self.assertEqual(response.status, 202)
            job = json.load(response)
        deadline = time.monotonic() + 40
        while time.monotonic() < deadline:
            with urlopen(f"{self.endpoint}/{job['id']}", timeout=5) as response:
                result = json.load(response)
            if result["status"] in ("succeeded", "failed"):
                return result
            time.sleep(0.2)
        self.fail(f"Timed out waiting for {job['id']} on Python {version}")

    def test_each_runtime_runs_in_a_fresh_guest(self) -> None:
        for version in PYTHON_VERSIONS:
            with self.subTest(version=version):
                result = self.execute(
                    "import os, sys, pathlib\n"
                    "assert 'sandbox.run=1' in pathlib.Path('/proc/cmdline').read_text()\n"
                    "assert os.geteuid() == os.getegid() == 65534\n"
                    "assert os.getgroups() == []\n"
                    "assert os.listdir('/sys/class/net') == ['lo']\n"
                    "assert os.statvfs('/').f_flag & os.ST_RDONLY\n"
                    "assert not {'AMQP_URL', 'WORKER_DATABASE_URL', 'DATABASE_URL'} & os.environ.keys()\n"
                    "pathlib.Path('/tmp/previous').touch(exist_ok=False)\n"
                    "print(f'{sys.version_info.major}.{sys.version_info.minor}', 6 * 7)\n",
                    version,
                )
                self.assertEqual(result["stderr"], "")
                self.assertEqual(result["exit_code"], 0)
                self.assertEqual(result["status"], "succeeded")
                self.assertEqual(result["stdout"], f"{version} 42\n")

    def test_program_error_is_delivered_and_next_step_can_run(self) -> None:
        result = self.execute(
            "import sys\nprint('привет')\nsys.stderr.write('oops')\nsys.exit(7)"
        )
        self.assertEqual(result["status"], "failed")
        self.assertEqual(result["exit_code"], 7)
        self.assertEqual(result["stdout"], "привет\n")
        self.assertEqual(result["stderr"], "oops")
        following = self.execute("print(42)")
        self.assertEqual(following["step_number"], 2)
        self.assertEqual(following["stdout"], "42\n")

    def test_timeout_and_output_limit(self) -> None:
        timeout = self.execute("import time; time.sleep(30)")
        self.assertEqual(timeout["exit_code"], 124)
        self.assertEqual(timeout["status"], "failed")
        overflow = self.execute("print('x' * 100000)")
        self.assertEqual(overflow["exit_code"], 125)
        self.assertEqual(len(str(overflow["stdout"])), 64 * 1024)
