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
            self.assertEqual(output.read_text(), f"source_sha={pinned}\n")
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
