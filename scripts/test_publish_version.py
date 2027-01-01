import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Final
from unittest.mock import patch

import publish_version as publication

CREATE_TEXT: Final = "x"
CREATE_BINARY: Final = "xb"
REPO_KEY: Final = "GITHUB_REPOSITORY"
SHA_KEY: Final = "GITHUB_SHA"
REPO: Final = "jcfangc/boring-linter"
SHA: Final = "abc"
ENTRY: Final = "__main__"
TAG: Final = "v0.1.1"
ARCHIVE: Final = "boring-linter-v0.1.1-x86_64-unknown-linux-gnu.tar.gz"
DRAFT: Final = "draft"
HTML_URL: Final = "html_url"
URL: Final = "https://example.test/release"
ID: Final = "id"
RELEASE_ID: Final = 42
NAME: Final = "name"
SUMS: Final = "SHA256SUMS"
TWICE: Final = 2
ONCE: Final = 1
EMPTY_SIZE: Final = 0
TAG_NAME: Final = "tag_name"
TEMP_TAG: Final = "untagged-123"
OTHER_ID: Final = 43
OTHER_TEMP_TAG: Final = "untagged-456"
EARLIER_TAG: Final = "v0.1.0"
ENVIRON: Final = "os.environ"
RECORD: Final = "release_record"
VERIFY_PUBLIC: Final = "published_assets"
RUN: Final = "run"
CAPTURE: Final = "capture"
DOWNLOAD: Final = "download_asset"
BUILD: Final = "make_archive"
VERIFY: Final = "verify_download"
NATIVE: Final = "verify_native_tools"
UPLOAD: Final = "upload_asset"
GH: Final = "gh"
API: Final = "api"
METHOD: Final = "--method"
PATCH: Final = "PATCH"
ENDPOINT: Final = "repos/jcfangc/boring-linter/releases/42"
DRAFT_BINARY: Final = "draft/binary"
POST: Final = "POST"
RELEASES: Final = "repos/jcfangc/boring-linter/releases"
ASSETS: Final = "repos/jcfangc/boring-linter/releases/42/assets"
OUTPUT_FILE: Final = "out"
DIGIT: Final = "1"
SHA_LENGTH: Final = 40
DRAFT_FOLDER: Final = "draft-download"
FIRST: Final = 0
PREFIX_LENGTH: Final = 5
STOP: Final = "stop after opening draft assets"
NEW_TAG: Final = "v0.1.2"
OTHER_REPO: Final = "owner/repo"
BINARY: Final = "boring-linter"
NATIVE_COMMAND: Final = "native tests"
ARTIFACT: Final = b"artifact"
REF_LIST: Final = '[{"ref":"refs/tags/v0.1.1"}]'


# boring:reason[24] Reuse one simulated Actions environment across all release attempts.
ENV: Final = {
    REPO_KEY: REPO,
    SHA_KEY: SHA,
}


# boring:reason[24] A public release supplies a permanent URL and must never enter the upload path.
PUBLIC_RECORD: Final = {DRAFT: False, HTML_URL: URL}
# boring:reason[24] Draft retries and fresh creation must continue with the same release identifier.
PRIVATE_RECORD: Final = {DRAFT: True, ID: RELEASE_ID}
PARTIAL: Final = (
    '[{"name":"boring-linter-v0.1.1-x86_64-unknown-linux-gnu.tar.gz","id":100}]'
)
COMPLETE: Final = '[{"name":"boring-linter-v0.1.1-x86_64-unknown-linux-gnu.tar.gz","id":100},{"name":"SHA256SUMS","id":101}]'
# boring:reason[24] The mock consumes the pin, initial asset listing and post-upload listing in order.
RESUME_RESPONSES: Final = [SHA, PARTIAL, COMPLETE]
# boring:reason[24] A complete draft returns the same listing both before and after verification.
COMPLETE_RESPONSES: Final = [SHA, COMPLETE, COMPLETE]
# boring:reason[24] Preserve the exact method and endpoint prefix when making a private draft public.
PUBLISH_COMMAND: Final = [GH, API, METHOD, PATCH, ENDPOINT]
# boring:reason[24] Pin the draft creation command independently of optional release fields.
CREATE_COMMAND: Final = [GH, API, METHOD, POST, RELEASES]
# boring:reason[24] A fresh draft is queried by identifier without another releases listing.
LIST_COMMAND: Final = [GH, API, ASSETS]
TOKEN: Final = "fixture-token"
TOKEN_ENV: Final = "GH_TOKEN"
SECONDARY_ENV: Final = "GITHUB_TOKEN"
ENV_ARG: Final = "env"
SOURCE_ATTR: Final = "BINARY_SOURCE"
VERSION_OUTPUT: Final = "boring-linter 0.1.1"
PROBE: Final = b"#!/bin/sh\nexit 0\n"
ASCII: Final = "ascii"
SOURCE_NAME: Final = "fixture-binary"


# Replace remote operations with deterministic command responses.
VERIFY_PAIR: Final = "verify_pair"
ARCHIVE_BYTES: Final = b"native payload"


# Cover publication across fresh, resumed and already public releases.
class PublicationTests(unittest.TestCase):
    def test_native_digest_and_download_have_distinct_destinations(self) -> None:
        # The release job downloads into a fresh draft directory.
        with tempfile.TemporaryDirectory() as name:
            # Reproduce the release layout with a separate inputs directory.
            folder: Path = Path(name)
            source: Path = folder / publication.NATIVE_FOLDER
            source.mkdir()
            draft: Path = folder / publication.DRAFT_FOLDER
            draft.mkdir()
            self.create_bundles(source)
            # Mock remote transfer while keeping real checksum generation.
            with (
                patch.dict(ENVIRON, NATIVE_ASSETS=str(source)),
                patch.object(publication, VERIFY_PAIR) as verify,
            ):
                # Verification must be able to create the remote copy exclusively.
                verify.side_effect = self.verify_destination
                publication.publish_native(REPO, PRIVATE_RECORD, TAG, draft)
            self.assertEqual(verify.call_count, TWICE)

    def create_bundles(self, source: Path) -> None:
        # Create both required archives before exercising draft publication.
        # boring:reason[24] Both platform names are fixed by the release matrix.
        # boring:reason[26] Both platform names are fixed by the release matrix.
        for host in (publication.MAC_TARGET, publication.WIN_TARGET):
            # Supply only the original archives from the native jobs.
            path: Path = (
                source / f"{publication.BINARY}-{TAG}-{host}{publication.TAR_SUFFIX}"
            )
            with path.open(CREATE_BINARY) as binary:
                # The digest needs a nonempty payload to distinguish the two locations.
                binary.write(ARCHIVE_BYTES)

    def verify_destination(
        self, repo: str, record: dict, folder: Path, bundle: Path, sums: Path
    ) -> None:
        # Verify the generated digest before simulating the remote copy.
        self.assertEqual(repo, REPO)
        self.assertEqual(record, PRIVATE_RECORD)
        self.assertEqual(sums.read_text(), publication.checksum(bundle))
        # Simulate a remote download with the same exclusive creation mode as GitHub CLI.
        with (folder / sums.name).open(CREATE_BINARY) as output:
            # The remote checksum must be created without touching the local one.
            output.write(sums.read_bytes())

    def test_existing_release_leaves_assets_untouched(self) -> None:
        # Simulate a release that was already public when the retry began.
        with (
            patch.dict(ENVIRON, ENV),
            patch.object(publication, RECORD, return_value=PUBLIC_RECORD),
            patch.object(publication, VERIFY_PUBLIC) as verify,
            patch.object(publication, RUN) as run,
        ):
            # The retry may verify existing assets without publishing again.
            publication.publish_release(TAG)
        verify.assert_called_once()
        run.assert_not_called()

    def test_existing_empty_download_is_preserved(self) -> None:
        # A collision must stop the download before the external command runs.
        with (
            tempfile.TemporaryDirectory() as directory,
            patch.object(publication.subprocess, RUN) as run,
        ):
            # An empty marker is an existing asset too.
            marker: Path = Path(directory) / ARCHIVE
            marker.touch(exist_ok=False)
            with self.assertRaises(FileExistsError):
                # The target is already allocated by another owner.
                # boring:reason[24] The download API requires one asset record with a single numeric ID.
                publication.download_asset(REPO, {ID: RELEASE_ID}, marker)
            run.assert_not_called()
            self.assertEqual(marker.stat().st_size, EMPTY_SIZE)

    def test_retry_uploads_only_the_missing_release_asset(self) -> None:
        # Simulate a draft download without contacting the release service.
        def download(_repo: str, _asset: object, path: Path) -> None:
            # Match the production downloader’s no-clobber contract.
            with path.open(CREATE_BINARY) as output:
                # A second download to the same path is a fixture error.
                output.write(ARTIFACT)

        # The first listing lacks the checksum and the second includes both assets.
        with (
            patch.dict(ENVIRON, ENV),
            patch.object(publication, RECORD, return_value=PRIVATE_RECORD),
            patch.object(
                publication,
                CAPTURE,
                side_effect=RESUME_RESPONSES,
            ),
            patch.object(
                publication,
                DOWNLOAD,
                side_effect=download,
            ),
            patch.object(publication, BUILD) as build,
            patch.object(
                publication,
                VERIFY,
                side_effect=lambda directory, _bundle, _tag: directory / BINARY,
            ) as verify,
            patch.object(publication, NATIVE) as native,
            patch.object(publication, VERIFY_PUBLIC) as delivered,
            patch.object(publication, UPLOAD) as upload,
            patch.object(publication, RUN) as run,
        ):
            # Check publication ordering at the moment native tests begin.
            def assert_draft_is_still_private(binary: Path) -> None:
                # No PATCH request may precede native verification.
                run.assert_not_called()
                self.assertEqual(binary, verify.call_args.args[FIRST] / BINARY)
                self.assertEqual(binary.parent.name, DRAFT_FOLDER)

            # The callback observes the actual arguments supplied by the release workflow.
            native.side_effect = assert_draft_is_still_private
            publication.publish_release(TAG)
        build.assert_not_called()
        self.assertEqual(verify.call_count, TWICE)
        native.assert_called_once()
        delivered.assert_called_once()
        upload.assert_called_once()
        self.assertEqual(upload.call_args.args[ONCE].name, SUMS)
        run.assert_called_once()
        self.assertSequenceEqual(run.call_args.args[:PREFIX_LENGTH], PUBLISH_COMMAND)

    def test_failed_native_check_does_not_make_the_draft_public(self) -> None:
        # Resume a complete draft while making the native tool check fail.
        with (
            patch.dict(ENVIRON, ENV),
            patch.object(publication, RECORD, return_value=PRIVATE_RECORD),
            patch.object(
                publication,
                CAPTURE,
                side_effect=COMPLETE_RESPONSES,
            ),
            patch.object(publication, DOWNLOAD),
            patch.object(publication, BUILD) as build,
            patch.object(publication, VERIFY, return_value=Path(DRAFT_BINARY)),
            patch.object(
                publication,
                NATIVE,
                side_effect=subprocess.CalledProcessError(ONCE, NATIVE_COMMAND),
            ) as native,
            patch.object(publication, VERIFY_PUBLIC) as delivered,
            patch.object(publication, UPLOAD) as upload,
            patch.object(publication, RUN) as run,
        ):
            # The failing check must interrupt publication.
            with self.assertRaises(subprocess.CalledProcessError):
                # Use the real orchestration with only its external operations replaced.
                publication.publish_release(TAG)
        native.assert_called_once_with(Path(DRAFT_BINARY))
        run.assert_not_called()
        delivered.assert_not_called()
        build.assert_not_called()
        upload.assert_not_called()

    def test_fresh_draft_uses_create_response_without_list_readback(self) -> None:
        # Return a fresh draft ID before it appears in list responses.
        with (
            patch.dict(ENVIRON, ENV),
            patch.object(publication, RECORD, return_value=None) as lookup,
            patch.object(
                publication,
                CAPTURE,
                # boring:reason[24] Sequence pin lookup, creation response and a deliberate stop at the first asset read.
                side_effect=[
                    SHA,
                    publication.json.dumps(PRIVATE_RECORD),
                    RuntimeError(STOP),
                ],
            ) as capture,
        ):
            # Require the failure to occur at the asset request rather than during creation.
            with self.assertRaisesRegex(RuntimeError, STOP):
                # The following assertions inspect the exact API calls preceding the stop.
                publication.publish_release(NEW_TAG)
        lookup.assert_called_once()
        self.assertSequenceEqual(
            capture.call_args_list[ONCE].args[:PREFIX_LENGTH],
            CREATE_COMMAND,
        )
        self.assertSequenceEqual(
            capture.call_args_list[TWICE].args,
            LIST_COMMAND,
        )

    def test_summary_requires_an_existing_file_and_preserves_prior_data(self) -> None:
        # Only the runner creates the summary file.
        directory: str = self.enterContext(tempfile.TemporaryDirectory())
        # A missing runner output must stay absent.
        target: Path = Path(directory) / OUTPUT_FILE
        with patch.dict(ENVIRON, GITHUB_STEP_SUMMARY=str(target)):
            # Fail before this step can accidentally create a replacement.
            with self.assertRaises(FileNotFoundError):
                # Simulate an unavailable runner-owned file.
                publication.summary(TAG)
            self.assertFalse(target.exists())
            with target.open(CREATE_TEXT, encoding=publication.UTF8) as initial:
                # Represent output written earlier in the job.
                initial.write(EARLIER_TAG)
            publication.summary(TAG)
            self.assertEqual(
                target.read_text(encoding=publication.UTF8),
                EARLIER_TAG + TAG + publication.PARAGRAPH,
            )

    def test_existing_pin_reuses_the_original_commit(self) -> None:
        # Give this workflow run an isolated GitHub output file.
        with tempfile.TemporaryDirectory() as directory:
            # Use a full-length original commit distinct from the triggering commit.
            output: Path = Path(directory) / OUTPUT_FILE
            output.touch(exist_ok=False)
            pinned: str = DIGIT * SHA_LENGTH
            with (
                patch.dict(ENVIRON, ENV, GITHUB_OUTPUT=str(output)),
                patch.object(
                    publication,
                    CAPTURE,
                    # boring:reason[24] The mock returns the matching tag list and then its immutable target.
                    side_effect=[REF_LIST, pinned],
                ),
                patch.object(publication, RUN) as run,
            ):
                # Read the existing tag without attempting to move it.
                publication.pin_version(TAG)
            self.assertEqual(
                output.read_text(), f"source_sha={pinned}\nrelease_tag=v0.1.1\n"
            )
        run.assert_not_called()

    def test_github_temporary_draft_tag_is_discovered_by_title(self) -> None:
        # Reproduce the temporary tag GitHub assigns to a matching draft title.
        draft: dict = PRIVATE_RECORD.copy()
        draft.update(tag_name=TEMP_TAG, name=TAG)
        # boring:reason[24] Supply another draft record with a different title as a negative control.
        unrelated: dict = {
            DRAFT: True,
            ID: OTHER_ID,
            TAG_NAME: OTHER_TEMP_TAG,
            NAME: EARLIER_TAG,
        }
        with patch.object(
            publication,
            CAPTURE,
            # boring:reason[24] GitHub slurp returns pages containing records, with the unrelated draft first.
            return_value=publication.json.dumps([[unrelated, draft]]),
        ):
            # The title must discriminate between two temporary tag names.
            self.assertEqual(publication.release_record(OTHER_REPO, TAG), draft)

    def test_download_verification_does_not_pass_release_tokens(self) -> None:
        # Build and extract a real tar archive while keeping every external command mocked.
        with tempfile.TemporaryDirectory() as directory:
            # The binary source and extracted target must be separate files.
            root: Path = Path(directory)
            source: Path = root / SOURCE_NAME
            with source.open(CREATE_BINARY) as output:
                # Keep an existing probe intact even if its name collides.
                output.write(PROBE)
            bundle: Path = root / ARCHIVE
            with (
                patch.object(publication, SOURCE_ATTR, str(source)),
                patch.object(publication, RUN),
            ):
                # Substitute only the build result, retaining the real archive writer.
                publication.make_archive(bundle)
            with (root / SUMS).open(CREATE_TEXT, encoding=ASCII) as output:
                # Fail if the temporary workspace already contains this file.
                output.write(publication.checksum(bundle))
            with (
                patch.dict(ENVIRON, GH_TOKEN=TOKEN, GITHUB_TOKEN=TOKEN),
                patch.object(
                    publication, CAPTURE, return_value=VERSION_OUTPUT
                ) as version,
                patch.object(publication, RUN) as tests,
            ):
                # Inspect both child environments before the CI credential patch exits.
                binary: Path = publication.verify_download(root, bundle, TAG)
                self.assertEqual(binary.read_bytes(), PROBE)
                self.assertNotIn(TOKEN_ENV, version.call_args.kwargs[ENV_ARG])
                self.assertNotIn(SECONDARY_ENV, version.call_args.kwargs[ENV_ARG])
                self.assertNotIn(TOKEN_ENV, tests.call_args.kwargs[ENV_ARG])
                self.assertNotIn(SECONDARY_ENV, tests.call_args.kwargs[ENV_ARG])


# Direct execution should run the same cases as unittest discovery.
if __name__ == ENTRY:
    unittest.main()
