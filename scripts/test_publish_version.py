import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import publish_version as publication


ENV = {
    "GITHUB_REPOSITORY": "jcfangc/boring-linter",
    "GITHUB_SHA": "abc",
}


class PublicationTests(unittest.TestCase):
    def test_existing_release_leaves_assets_untouched(self) -> None:
        record = {"draft": False, "html_url": "https://example.test/release"}
        with (
            patch.dict("os.environ", ENV),
            patch.object(publication, "release_record", return_value=record),
            patch.object(publication, "published_assets") as verify,
            patch.object(publication, "run") as run,
        ):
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
            patch.object(
                publication,
                "capture",
                side_effect=[
                    "abc",
                    publication.json.dumps([original]),
                    publication.json.dumps([original, sums]),
                ],
            ),
            patch.object(
                publication,
                "download_asset",
                side_effect=lambda _repo, _asset, path: path.write_bytes(b"artifact"),
            ),
            patch.object(publication, "make_archive") as build,
            patch.object(
                publication,
                "verify_download",
                side_effect=lambda directory, _bundle, _tag: (
                    directory / "boring-linter"
                ),
            ) as verify,
            patch.object(publication, "verify_native_tools") as native,
            patch.object(publication, "published_assets") as delivered,
            patch.object(publication, "upload_asset") as upload,
            patch.object(publication, "run") as run,
        ):

            def assert_draft_is_still_private(binary: Path) -> None:
                run.assert_not_called()
                self.assertEqual(binary, verify.call_args.args[0] / "boring-linter")
                self.assertEqual(binary.parent.name, "draft-download")

            native.side_effect = assert_draft_is_still_private
            publication.publish_release(tag)
        build.assert_not_called()
        self.assertEqual(verify.call_count, 2)
        native.assert_called_once()
        delivered.assert_called_once()
        commands = [entry.args for entry in run.call_args_list]
        upload.assert_called_once()
        self.assertEqual(upload.call_args.args[1].name, "SHA256SUMS")
        self.assertEqual(len(commands), 1)
        self.assertEqual(
            commands[0][:5],
            (
                "gh",
                "api",
                "--method",
                "PATCH",
                "repos/jcfangc/boring-linter/releases/42",
            ),
        )

    def test_failed_native_check_does_not_make_the_draft_public(self) -> None:
        tag = "v0.1.1"
        draft = {"draft": True, "id": 42}
        assets = [
            {"name": "boring-linter-v0.1.1-x86_64-unknown-linux-gnu.tar.gz", "id": 100},
            {"name": "SHA256SUMS", "id": 101},
        ]
        with (
            patch.dict("os.environ", ENV),
            patch.object(publication, "release_record", return_value=draft),
            patch.object(
                publication,
                "capture",
                side_effect=[
                    "abc",
                    publication.json.dumps(assets),
                    publication.json.dumps(assets),
                ],
            ),
            patch.object(publication, "download_asset"),
            patch.object(publication, "make_archive") as build,
            patch.object(
                publication, "verify_download", return_value=Path("draft/binary")
            ),
            patch.object(
                publication,
                "verify_native_tools",
                side_effect=subprocess.CalledProcessError(1, "native tests"),
            ) as native,
            patch.object(publication, "published_assets") as delivered,
            patch.object(publication, "upload_asset") as upload,
            patch.object(publication, "run") as run,
        ):
            with self.assertRaises(subprocess.CalledProcessError):
                publication.publish_release(tag)
        native.assert_called_once_with(Path("draft/binary"))
        run.assert_not_called()
        delivered.assert_not_called()
        build.assert_not_called()
        upload.assert_not_called()

    def test_fresh_draft_uses_create_response_without_list_readback(self) -> None:
        draft = {"draft": True, "id": 42}
        with (
            patch.dict("os.environ", ENV),
            patch.object(publication, "release_record", return_value=None) as lookup,
            patch.object(
                publication,
                "capture",
                side_effect=[
                    "abc",
                    publication.json.dumps(draft),
                    RuntimeError("stop after opening draft assets"),
                ],
            ) as capture,
        ):
            with self.assertRaisesRegex(
                RuntimeError, "stop after opening draft assets"
            ):
                publication.publish_release("v0.1.2")
        lookup.assert_called_once()
        self.assertEqual(
            capture.call_args_list[1].args[:5],
            ("gh", "api", "--method", "POST", "repos/jcfangc/boring-linter/releases"),
        )
        self.assertEqual(
            capture.call_args_list[2].args,
            ("gh", "api", "repos/jcfangc/boring-linter/releases/42/assets"),
        )

    def test_existing_pin_reuses_the_original_commit(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "out"
            pinned = "1" * 40
            with (
                patch.dict("os.environ", ENV | {"GITHUB_OUTPUT": str(output)}),
                patch.object(
                    publication,
                    "capture",
                    side_effect=['[{"ref":"refs/tags/v0.1.1"}]', pinned],
                ),
                patch.object(publication, "run") as run,
            ):
                publication.pin_version("v0.1.1")
            self.assertEqual(
                output.read_text(), f"source_sha={pinned}\nrelease_tag=v0.1.1\n"
            )
        run.assert_not_called()

    def test_github_temporary_draft_tag_is_discovered_by_title(self) -> None:
        draft = {"draft": True, "id": 42, "tag_name": "untagged-123", "name": "v0.1.1"}
        unrelated = {
            "draft": True,
            "id": 43,
            "tag_name": "untagged-456",
            "name": "v0.1.0",
        }
        with patch.object(
            publication,
            "capture",
            return_value=publication.json.dumps([[unrelated, draft]]),
        ):
            self.assertEqual(publication.release_record("owner/repo", "v0.1.1"), draft)


if __name__ == "__main__":
    unittest.main()
