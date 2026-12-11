import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import publish_version as publication


IMAGE = "ghcr.io/jcfangc/boring-linter"
DIGEST = "sha256:" + "a" * 64
ENV = {
    "OCI_IMAGE_NAME": IMAGE,
    "GITHUB_REPOSITORY": "jcfangc/boring-linter",
    "GITHUB_SERVER_URL": "https://github.com",
    "GITHUB_SHA": "abc",
}


class PublicationTests(unittest.TestCase):
    def test_existing_oci_version_has_no_writes(self) -> None:
        with patch.dict("os.environ", ENV), patch.object(publication, "image_digest", return_value=DIGEST) as inspect, patch.object(publication, "verify_oci") as verify, patch.object(publication, "run") as run:
            publication.publish_oci("v0.1.1")
        inspect.assert_called_once_with(f"{IMAGE}:v0.1.1")
        verify.assert_called_once_with(f"{IMAGE}@{DIGEST}", "v0.1.1")
        run.assert_not_called()

    def test_legacy_oci_does_not_build_or_retag(self) -> None:
        digest = publication.LEGACY_OCI["v0.1.0"]
        with patch.dict("os.environ", ENV), patch.object(publication, "image_digest", side_effect=[None, digest]), patch.object(publication, "run") as run:
            publication.publish_oci("v0.1.0")
        run.assert_not_called()

    def test_oci_retry_verifies_and_promotes_existing_candidate(self) -> None:
        with patch.dict("os.environ", ENV), patch.object(publication, "image_digest", side_effect=[None, DIGEST, None, DIGEST]), patch.object(publication, "verify_oci") as verify, patch.object(publication, "run") as run:
            publication.publish_oci("v0.1.1")
        verify.assert_called_once_with(f"{IMAGE}@{DIGEST}", "v0.1.1")
        run.assert_called_once_with("docker", "buildx", "imagetools", "create", "--prefer-index=false", "--tag", f"{IMAGE}:v0.1.1", "--tag", f"{IMAGE}:latest", f"{IMAGE}@{DIGEST}")

    def test_existing_release_leaves_assets_untouched(self) -> None:
        record = {"draft": False, "html_url": "https://example.test/release"}
        with patch.dict("os.environ", ENV), patch.object(publication, "release_record", return_value=record), patch.object(publication, "published_assets") as verify, patch.object(publication, "run") as run:
            publication.publish_release("v0.1.1")
        verify.assert_called_once()
        run.assert_not_called()

    def test_retry_uploads_only_the_missing_release_asset(self) -> None:
        tag = "v0.1.1"
        archive = "boring-linter-v0.1.1-x86_64-unknown-linux-gnu.tar.gz"
        draft = {"draft": True, "id": 42}
        original = {"name": archive, "id": 100}
        sums = {"name": "SHA256SUMS", "id": 101}
        with (
            patch.dict("os.environ", ENV),
            patch.object(publication, "release_record", return_value=draft),
            patch.object(publication, "capture", side_effect=["abc", publication.json.dumps([original]), publication.json.dumps([original, sums])]),
            patch.object(publication, "download_asset", side_effect=lambda _repo, _asset, path: path.write_bytes(b"artifact")),
            patch.object(publication, "make_archive") as build,
            patch.object(publication, "verify_download") as verify,
            patch.object(publication, "published_assets") as delivered,
            patch.object(publication, "upload_asset") as upload,
            patch.object(publication, "run") as run,
        ):
            publication.publish_release(tag)
        build.assert_not_called()
        self.assertEqual(verify.call_count, 2)
        delivered.assert_called_once()
        commands = [entry.args for entry in run.call_args_list]
        upload.assert_called_once()
        self.assertEqual(upload.call_args.args[1].name, "SHA256SUMS")
        self.assertEqual(len(commands), 1)
        self.assertEqual(commands[0][:5], ("gh", "api", "--method", "PATCH", "repos/jcfangc/boring-linter/releases/42"))

    def test_existing_pin_reuses_the_original_commit(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "out"
            pinned = "1" * 40
            with patch.dict("os.environ", ENV | {"GITHUB_OUTPUT": str(output)}), patch.object(publication, "capture", side_effect=['[{"ref":"refs/tags/v0.1.1"}]', pinned]), patch.object(publication, "run") as run:
                publication.pin_version("v0.1.1")
            self.assertEqual(output.read_text(), f"source_sha={pinned}\n")
        run.assert_not_called()

    def test_github_temporary_draft_tag_is_discovered_by_title(self) -> None:
        draft = {"draft": True, "id": 42, "tag_name": "untagged-123", "name": "v0.1.1"}
        unrelated = {"draft": True, "id": 43, "tag_name": "untagged-456", "name": "v0.1.0"}
        with patch.object(publication, "capture", return_value=publication.json.dumps([[unrelated, draft]])):
            self.assertEqual(publication.release_record("owner/repo", "v0.1.1"), draft)

    def test_registry_requires_definite_absence_before_push(self) -> None:
        ref = f"{IMAGE}:v0.1.1"
        with patch.object(publication.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", f"ERROR: {ref}: not found\n")):
            self.assertIsNone(publication.image_digest(ref))
        with patch.object(publication.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", "ERROR: unexpected status 401 Unauthorized\n")):
            with self.assertRaises(RuntimeError):
                publication.image_digest(ref)


if __name__ == "__main__":
    unittest.main()
