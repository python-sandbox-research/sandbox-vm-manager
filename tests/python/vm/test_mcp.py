import json
import os
import time
import unittest
import uuid
from urllib.request import Request, urlopen


@unittest.skipUnless(os.getenv("SANDBOX_API_URL"), "requires running Compose with KVM")
class McpTests(unittest.TestCase):
    def rpc(self, method: str, **params: object) -> dict:
        request = Request(
            os.environ["SANDBOX_API_URL"] + "/mcp",
            json.dumps(
                {"jsonrpc": "2.0", "id": 1, "method": method, "params": params}
            ).encode(),
            {
                "Accept": "application/json, text/event-stream",
                "Content-Type": "application/json",
                "MCP-Protocol-Version": "2025-11-25",
            },
        )
        with urlopen(request, timeout=15) as response:
            message = json.load(response)
        self.assertNotIn("error", message)
        return message["result"]

    def test_tool_runs_in_guest_and_returns_the_stored_result(self) -> None:
        tools = self.rpc("tools/list")["tools"]
        self.assertEqual(
            {tool["name"] for tool in tools}, {"execute_code", "get_execution"}
        )
        session = str(uuid.uuid4())
        submitted = self.rpc(
            "tools/call",
            name="execute_code",
            arguments={
                "session_id": session,
                "language": "python",
                "version": "3.13",
                "code": (
                    "import os, pathlib\n"
                    "assert 'sandbox.run=1' in pathlib.Path('/proc/cmdline').read_text()\n"
                    "print(os.geteuid(), 6 * 7)"
                ),
            },
        )
        self.assertFalse(submitted["isError"], submitted)
        execution = submitted["structuredContent"]
        deadline = time.monotonic() + 40
        while time.monotonic() < deadline:
            reply = self.rpc(
                "tools/call", name="get_execution", arguments={"id": execution["id"]}
            )
            self.assertFalse(reply["isError"], reply)
            result = reply["structuredContent"]
            if result["status"] == "succeeded":
                self.assertEqual(result["id"], execution["id"])
                self.assertEqual(result["session_id"], session)
                self.assertEqual(result["step_number"], 1)
                self.assertEqual(result["stdout"], "65534 42\n")
                self.assertEqual(result["stderr"], "")
                self.assertEqual(result["exit_code"], 0)
                return
            time.sleep(0.2)
        self.fail(f"Timed out waiting for {execution['id']}")
