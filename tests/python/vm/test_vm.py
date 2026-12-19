import subprocess
import unittest
from dataclasses import replace
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import ClassVar
from unittest.mock import patch

from build.guest.vm.artifacts.prepare_artifact import prepare_artifact
from build.guest.vm.artifacts.publish_profile import publish_profile
from build.guest.vm.checks.check_guest import check_guest
from build.guest.vm.config.kernel_config import KernelConfig
from build.guest.vm.config.python_image import PythonImage
from build.guest.vm.docker.ensure_image import ensure_image
from build.guest.vm.models.architecture import Architecture
from build.guest.vm.models.artifact import Artifact
from build.guest.vm.models.guest import Guest
from build.rootfs.fingerprint import GUEST_SOURCES, fingerprint


class GuestTests(unittest.TestCase):
    guest: ClassVar[Guest] = Guest(
        "3.15",
        PythonImage(version="3.15.2", image="python:test", rootfs_image="rootfs:test"),
        Architecture.AARCH64,
        KernelConfig(
            version="6.18.62",
            image="kernel:test",
            base_url="https://example.invalid/kernels",
            sha256_arm64="arm64",
            sha256_amd64="amd64",
        ),
        "debian:test",
    )
    kernel: ClassVar[Artifact] = Artifact("sha256:" + "a" * 64, Architecture.AARCH64)
    rootfs: ClassVar[Artifact] = Artifact("sha256:" + "b" * 64, Architecture.AARCH64)

    def test_profile_is_scoped_by_architecture_language_and_version(self) -> None:
        with patch(
            "build.guest.vm.artifacts.publish_profile.run", return_value="stage"
        ) as run:
            publish_profile("store", "lua", "5.4.7", self.kernel, self.rootfs)
            run.assert_any_call(
                "docker",
                "exec",
                "store",
                "mv",
                "-T",
                "stage",
                "/vm/profiles/aarch64/lua/5.4.7",
            )

    def test_invalid_runtime_identifiers_are_rejected_before_publication(self) -> None:
        with patch("build.guest.vm.artifacts.publish_profile.run") as run:
            for language, version in [
                ("", "22"),
                ("..", "22"),
                ("lua", "a/b"),
                ("lua", "v" * 256),
            ]:
                with self.assertRaises(ValueError):
                    publish_profile(
                        "store", language, version, self.kernel, self.rootfs
                    )
            run.assert_not_called()

    def test_fingerprint_tracks_sources_and_python_version(self) -> None:
        with TemporaryDirectory() as directory:
            root = Path(directory)
            for name in GUEST_SOURCES:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text("original")
            with patch("build.rootfs.fingerprint.ROOT", root):
                original = fingerprint(self.guest)
                (root / "build/guest/check/main.py").write_text(
                    "raise RuntimeError('changed')"
                )
                self.assertNotEqual(original, fingerprint(self.guest))
                (root / "build/guest/check/main.py").write_text("original")
                self.assertEqual(original, fingerprint(self.guest))
                changed = replace(
                    self.guest,
                    python=replace(self.guest.python, version="3.15.99"),
                )
                self.assertNotEqual(original, fingerprint(changed))
                kernel_changed = replace(
                    self.guest, kernel=replace(self.guest.kernel, version="new")
                )
                self.assertEqual(original, fingerprint(kernel_changed))
                mirror_changed = replace(
                    self.guest,
                    python=replace(
                        self.guest.python,
                        rootfs_image="registry.example.invalid/rootfs@sha256:"
                        + "c" * 64,
                    ),
                )
                self.assertEqual(original, fingerprint(mirror_changed))

    def test_stale_guest_is_rejected_before_boot(self) -> None:
        with (
            patch("build.guest.vm.checks.check_guest.run", return_value="old") as run,
            patch("build.guest.vm.checks.check_guest.fingerprint", return_value="new"),
        ):
            with self.assertRaisesRegex(
                ValueError, "sources or build settings have changed"
            ):
                check_guest(self.guest, self.kernel, self.rootfs)
            self.assertEqual(run.call_count, 1)

    def test_successful_process_without_successful_guest_is_rejected(self) -> None:
        with (
            patch(
                "build.guest.vm.checks.check_guest.run",
                side_effect=["current", "Kernel panic"],
            ),
            patch(
                "build.guest.vm.checks.check_guest.fingerprint", return_value="current"
            ),
            self.assertRaisesRegex(ValueError, "Guest boot check failed"),
        ):
            check_guest(self.guest, self.kernel, self.rootfs)

    def test_failed_checksum_cleans_staging_without_publishing(self) -> None:
        failure = subprocess.CalledProcessError(1, ["sha256sum"])
        missing = subprocess.CalledProcessError(1, ["test"])
        with (
            patch(
                "build.guest.vm.artifacts.prepare_artifact.export_artifact",
                side_effect=lambda _, archive: archive.touch(),
            ),
            patch(
                "build.guest.vm.artifacts.prepare_artifact.run",
                side_effect=[missing, "/vm/.incoming.test\n", "", failure, ""],
            ) as run,
        ):
            with self.assertRaises(subprocess.CalledProcessError):
                prepare_artifact(self.rootfs, "rootfs.ext4", "store")
            self.assertFalse(any("mv" in call.args for call in run.call_args_list))
            run.assert_called_with(
                "docker", "exec", "store", "rm", "-rf", "/vm/.incoming.test"
            )

    def test_cached_artifact_is_not_exported_again(self) -> None:
        with (
            patch("build.guest.vm.artifacts.prepare_artifact.run", return_value=""),
            patch(
                "build.guest.vm.artifacts.prepare_artifact.export_artifact"
            ) as export,
        ):
            prepare_artifact(self.kernel, "vmlinux", "store")
            export.assert_not_called()

    def test_local_image_needs_no_registry_access(self) -> None:
        with patch(
            "build.guest.vm.docker.ensure_image.run", return_value=self.kernel.image_id
        ) as run:
            self.assertEqual(
                ensure_image("kernel:{arch}", Architecture.AARCH64, pull=True),
                self.kernel.image_id,
            )
            self.assertEqual(run.call_count, 2)
            self.assertTrue(all("inspect" in call.args for call in run.call_args_list))

    def test_test_mode_never_pulls_missing_images(self) -> None:
        missing = subprocess.CalledProcessError(1, ["docker", "image", "inspect"])
        with patch(
            "build.guest.vm.docker.ensure_image.run", side_effect=missing
        ) as run:
            with self.assertRaisesRegex(ValueError, "Ready image"):
                ensure_image("kernel:test", Architecture.AARCH64)
            self.assertEqual(run.call_count, 1)
