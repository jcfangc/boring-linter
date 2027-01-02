# boring:reason[110] Pinning, draft recovery and publishing share a single release identity. Keep their ordering visible in one protocol.
"""Publish a GitHub Release once without overwriting published assets."""

import argparse
import filecmp
import gzip
import hashlib
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Final, IO

import checks
import installation

# GitHub Actions environment and workflow dispatch.
CREATE_TEXT: Final = "x"
CREATE_BINARY: Final = "xb"
ENTRY: Final = "__main__"
REPOSITORY: Final = "GITHUB_REPOSITORY"
SHA: Final = "GITHUB_SHA"
PUBLISHED_SHA: Final = "PUBLISHED_SOURCE_SHA"
STEP_SUMMARY: Final = "GITHUB_STEP_SUMMARY"
OUTPUT: Final = "GITHUB_OUTPUT"
MAIN_REF: Final = "refs/heads/main"
GITHUB_REF: Final = "GITHUB_REF"
GH_TOKEN: Final = "GH_TOKEN"
GITHUB_TOKEN: Final = "GITHUB_TOKEN"
CHANNEL: Final = "channel"
PIN: Final = "pin"
RELEASE: Final = "release"
MAIN_ONLY: Final = "publishing is only allowed from main"

# Build and test the binary with the pinned Rust toolchain.
CARGO: Final = "cargo"
TOOLCHAIN: Final = "+1.92"
BUILD: Final = "build"
LOCKED: Final = "--locked"
RELEASE_BUILD: Final = "--release"
BINARY_SOURCE: Final = "target/release/boring-linter"
BINARY: Final = "boring-linter"
TEST: Final = "test"
TESTS: Final = "--tests"
TOOLCHAIN_ENV: Final = "RUSTUP_TOOLCHAIN"
TOOLCHAIN_VERSION: Final = "1.92"
TEST_RUNNER: Final = "BORING_LINTER_TEST_RUNNER"
VERSION_FLAG: Final = "--version"
MANIFEST: Final = "Cargo.toml"
VERSION: Final = "version"
PACKAGE: Final = "package"
TAG_PATTERN: Final = "v\\d+\\.\\d+\\.\\d+"
TAG_PREFIX: Final = "v"
SHA_PATTERN: Final = "[0-9a-f]{40}"

# Release records and Git refs use separate GitHub endpoints.
GH: Final = "gh"
API: Final = "api"
JQ: Final = "--jq"
COMMIT_SHA: Final = ".sha"
PAGINATE: Final = "--paginate"
SLURP: Final = "--slurp"
REPO_FLAG: Final = "--repo"
DIR_FLAG: Final = "--dir"
PATTERN: Final = "--pattern"
DOWNLOAD: Final = "download"
DRAFT: Final = "draft"
NAME: Final = "name"
METHOD: Final = "--method"
PATCH: Final = "PATCH"
POST: Final = "POST"
FIELD: Final = "-f"
TYPED_FIELD: Final = "-F"
PUBLIC: Final = "draft=false"
SILENT: Final = "--silent"
PRIVATE: Final = "draft=true"
AUTO_NOTES: Final = "generate_release_notes=true"
TAG_NAME: Final = "tag_name"
HTML_URL: Final = "html_url"
ID: Final = "id"
REF: Final = "ref"
TEMP_TAG: Final = "untagged-"

# Limit authenticated uploads to the GitHub asset endpoint.
UPLOAD_URL: Final = "upload_url"
BAD_TEMPLATE: Final = "release upload URL must be a string"
TEMPLATE_START: Final = "{"
HTTPS: Final = "https"
UPLOAD_HOST: Final = "uploads.github.com"
BAD_HOST: Final = "unexpected GitHub asset upload host"
QUERY: Final = "?"
CREATED: Final = 201
HEADER: Final = "-H"
DOWNLOAD_ACCEPT: Final = "Accept: application/octet-stream"
AUTHORIZATION: Final = "Authorization"
CONTENT_TYPE: Final = "Content-Type"
ACCEPT: Final = "Accept"
OCTET_STREAM: Final = "application/octet-stream"
API_JSON: Final = "application/vnd.github+json"
TIMEOUT: Final = 120

# Archive layout, validation and temporary download paths.
CHECKSUM_FILE: Final = "SHA256SUMS"
EXECUTABLE: Final = 0o755
BINARY_READ: Final = "rb"
BINARY_WRITE: Final = "wb"
CHECKSUM_MISMATCH: Final = "downloaded archive does not match SHA256SUMS"
TAR_READ: Final = "r:gz"
VERSION_MISMATCH: Final = "downloaded binary version does not match release tag"
APPEND: Final = "a"
EMPTY: Final = ""
ASCII: Final = "ascii"
BAD_ARCHIVE: Final = "unexpected release archive contents"
NO_BINARY: Final = "release archive has no binary"
RELEASE_PREFIX: Final = "boring-release-"
UTF8: Final = "utf-8"
PARAGRAPH: Final = "\n\n"
TAR_WRITE: Final = "w"
PUBLISHED_PREFIX: Final = "boring-published-"
SHA256: Final = "sha256"
REPRODUCIBLE_EPOCH: Final = 0
FIRST: Final = 0
SINGLE: Final = 1
DRAFT_FOLDER: Final = "draft-download"
PUBLISHED_FOLDER: Final = "published-download"


def run(*args: str, env: dict[str, str] | None = None) -> None:
    subprocess.run(args, env=env, check=True)


def capture(*args: str, env: dict[str, str] | None = None) -> str:
    return subprocess.check_output(args, text=True, env=env).strip()


def source_sha() -> str:
    return os.environ.get(PUBLISHED_SHA) or os.environ[SHA]


def version() -> str:
    with Path(MANIFEST).open(BINARY_READ) as manifest:
        # Use the checked-out package version as the sole tag source.
        tag: str = f"v{tomllib.load(manifest)[PACKAGE][VERSION]}"
    # Only stable three-component versions are published.
    if not re.fullmatch(TAG_PATTERN, tag):
        # Fail before making any GitHub request for an unsupported version.
        raise ValueError(f"unsupported release tag: {tag!r}")
    return tag


def summary(message: str) -> None:
    print(message, flush=True)
    # Local runs have no Actions summary file.
    if location := os.environ.get(STEP_SUMMARY):
        # Append to preserve earlier verification results from this step.
        with os.fdopen(
            os.open(location, os.O_WRONLY | os.O_APPEND), APPEND, encoding=UTF8
        ) as output:
            # Separate the message from the next Markdown paragraph.
            output.write(message + PARAGRAPH)


def release_record(repo: str, tag: str) -> dict[str, object] | None:
    records: list[list[dict]] = json.loads(
        capture(GH, API, PAGINATE, SLURP, f"repos/{repo}/releases?per_page=100")
    )

    # GitHub can expose an unpublished tag under a temporary name.
    def matches(item: dict) -> bool:
        # GitHub temporarily assigns an untagged name to some private drafts.
        return item[TAG_NAME] == tag or (
            item[DRAFT]
            and item[NAME] == tag
            and (not item[TAG_NAME] or item[TAG_NAME].startswith(TEMP_TAG))
        )

    # A second match is enough to prove there is no unambiguous draft to resume.
    candidates: filter[dict] = filter(matches, itertools.chain.from_iterable(records))
    first: dict | None = next(candidates, None)
    # Refuse to update a draft when the release list is ambiguous.
    if next(candidates, None) is not None:
        # Never choose between multiple drafts sharing a version.
        raise RuntimeError(f"multiple GitHub release records found for {tag}")
    return first


def make_archive(output: Path) -> None:
    write_archive(build_binary(verification_env()), output)


def build_binary(env: dict[str, str]) -> Path:
    run(CARGO, TOOLCHAIN, BUILD, LOCKED, RELEASE_BUILD, env=env)
    return Path(BINARY_SOURCE)


def write_archive(source: Path, output: Path) -> None:
    with (
        output.open(CREATE_BINARY) as raw,
        gzip.GzipFile(
            fileobj=raw, mode=BINARY_WRITE, filename=EMPTY, mtime=REPRODUCIBLE_EPOCH
        ) as compressed,
        tarfile.open(fileobj=compressed, mode=TAR_WRITE) as archive,
        source.open(BINARY_READ) as binary,
    ):
        # Stream a single executable with a stable name, mode and timestamp.
        info: tarfile.TarInfo = tarfile.TarInfo(BINARY)
        info.size = source.stat().st_size
        info.mode = EXECUTABLE
        archive.addfile(info, binary)


def checksum(archive: Path) -> str:
    with archive.open(BINARY_READ) as data:
        # Match the two-space delimiter expected by sha256sum.
        return f"{hashlib.file_digest(data, SHA256).hexdigest()}  {archive.name}\n"


def create_checksum(sums: Path, bundle: Path) -> None:
    with sums.open(CREATE_TEXT, encoding=ASCII) as output:
        # Refuse an existing file even if a previous attempt left it empty.
        output.write(checksum(bundle))


def download_asset(repo: str, asset: dict[str, object], location: Path) -> None:
    with location.open(CREATE_BINARY) as output:
        # Stream the asset by ID so private drafts can be verified before publication.
        subprocess.run(
            # boring:reason[24] Pass the repository-specific asset URL and buffering options in one subprocess argv.
            [
                GH,
                API,
                HEADER,
                DOWNLOAD_ACCEPT,
                f"repos/{repo}/releases/assets/{asset[ID]}",
            ],
            stdout=output,
            check=True,
        )


def upload_asset(record: dict[str, object], asset: Path) -> None:
    template: object = record[UPLOAD_URL]
    # Reject absent or malformed API template data before constructing a request.
    if not isinstance(template, str):
        # Only string templates can be expanded as upload URLs.
        raise ValueError(BAD_TEMPLATE)
    base: str = template.partition(TEMPLATE_START)[FIRST]
    parsed: urllib.parse.SplitResult = urllib.parse.urlsplit(base)
    # Validate the destination before attaching release credentials.
    if parsed.scheme != HTTPS or parsed.netloc != UPLOAD_HOST:
        # Do not send the token to an alternate host or over plaintext.
        raise ValueError(BAD_HOST)
    # boring:reason[24] Encode one filename as a query mapping to preserve special characters.
    url: str = base + QUERY + urllib.parse.urlencode({NAME: asset.name})
    request: urllib.request.Request = urllib.request.Request(
        url,
        data=asset.read_bytes(),
        method=POST,
        # boring:reason[24] urllib accepts the three request headers together as a mapping.
        headers={
            AUTHORIZATION: f"Bearer {os.environ[GH_TOKEN]}",
            CONTENT_TYPE: OCTET_STREAM,
            ACCEPT: API_JSON,
        },
    )
    with urllib.request.urlopen(request, timeout=TIMEOUT) as response:
        # GitHub must acknowledge creation of a new asset.
        if response.status != CREATED:
            # A different status must leave the draft unpublished.
            raise RuntimeError(
                f"unexpected GitHub asset upload response: {response.status}"
            )


def verification_env() -> dict[str, str]:
    """Keep release credentials out of downloaded binaries and test subprocesses."""
    env: dict[str, str] = os.environ.copy()
    env.pop(GH_TOKEN, None)
    env.pop(GITHUB_TOKEN, None)
    return env


def extract_verified(directory: Path, bundle: Path) -> Path:
    sums: Path = directory / CHECKSUM_FILE
    # Check the exact downloaded bytes before opening the archive.
    if sums.read_text(encoding=ASCII) != checksum(bundle):
        # A stale or mismatched checksum cannot authorize this binary.
        raise RuntimeError(CHECKSUM_MISMATCH)
    binary_path: Path = directory / BINARY
    with tarfile.open(bundle, TAR_READ) as archive:
        # Inspect the full member list before copying any payload.
        members: list[tarfile.TarInfo] = archive.getmembers()
        # Only the single expected regular file is executable release content.
        if (
            len(members) != SINGLE
            or members[FIRST].name != binary_path.name
            or not members[FIRST].isfile()
        ):
            # Reject alternate names, links and additional archive members.
            raise RuntimeError(BAD_ARCHIVE)
        extracted: IO[bytes] | None = archive.extractfile(members[FIRST])
        # A regular member must also supply a readable byte stream.
        if extracted is None:
            # An empty extraction handle must never reach the version check.
            raise RuntimeError(NO_BINARY)
        with extracted, binary_path.open(CREATE_BINARY) as binary:
            # Write to the predetermined destination without extracting archive paths.
            shutil.copyfileobj(extracted, binary)
    binary_path.chmod(EXECUTABLE)
    return binary_path


def verify_download(directory: Path, bundle: Path, tag: str) -> Path:
    binary_path: Path = extract_verified(directory, bundle)
    env: dict[str, str] = verification_env()
    env[TEST_RUNNER] = str(binary_path)
    # Verify the executable version before using it in any regression.
    if (
        capture(str(binary_path), VERSION_FLAG, env=env)
        != f"boring-linter {tag.removeprefix(TAG_PREFIX)}"
    ):
        # Reject a valid archive carrying the wrong release version.
        raise RuntimeError(VERSION_MISMATCH)
    run(
        CARGO,
        TOOLCHAIN,
        TEST,
        LOCKED,
        TESTS,
        env=env,
    )

    # The native tool checks must exercise this same verified executable.
    return binary_path


def verify_native_tools(binary: Path) -> None:
    env: dict[str, str] = verification_env()
    env[TOOLCHAIN_ENV] = TOOLCHAIN_VERSION
    checks.test_native_python(Path.cwd(), env, binary)


def published_assets(repo: str, tag: str, folder: Path, filename: str) -> None:
    run(
        GH,
        RELEASE,
        DOWNLOAD,
        tag,
        REPO_FLAG,
        repo,
        DIR_FLAG,
        str(folder),
        PATTERN,
        filename,
        PATTERN,
        CHECKSUM_FILE,
    )
    verify_download(folder, folder / filename, tag)


def release_assets(repo: str, release_id: object) -> dict[str, dict]:
    """Index this draft's uploaded assets by the names clients download."""
    items: list[dict] = json.loads(
        capture(GH, API, f"repos/{repo}/releases/{release_id}/assets")
    )
    # boring:reason[24] Reuse the remote asset index to check both the archive and its checksum.
    assets: dict[str, dict] = {}
    # Retain the IDs returned by GitHub for authenticated downloads.
    for item in items:
        # The asset name remains stable across retries of the same draft.
        assets[item[NAME]] = item
    return assets


NATIVE_DIR: Final = "NATIVE_ASSETS"
MAC_TARGET: Final = "aarch64-apple-darwin"
WIN_TARGET: Final = "x86_64-pc-windows-msvc"
EXT: Final = ".exe"
TAR_SUFFIX: Final = ".tar.gz"
DIGEST_SUFFIX: Final = ".sha256"
NATIVE_FOLDER: Final = "native-assets"
HOST_LINE: Final = "host: "
RUSTC: Final = "rustc"
VERBOSE: Final = "-vV"
LIBRARY: Final = "--lib"
PLATFORM_ERROR: Final = "Unsupported native runner"
SHORT: Final = "boring"
CHECK_CMD: Final = "check"
PATCH_ONLY: Final = "--patch-only"
RULE_FLAG: Final = "--rule"
LITERAL_RULE: Final = "23"


def native_package() -> None:
    host: str = next(
        line.removeprefix(HOST_LINE)
        # Read each rustc metadata field once.
        for line in capture(RUSTC, VERBOSE).splitlines()
        # Only the host triple determines the native package.
        if line.startswith(HOST_LINE)
    )
    # Reject accidental changes to runner architecture before selecting an asset name.
    if host != MAC_TARGET and host != WIN_TARGET:
        # Publication requires one artifact per declared target.
        raise RuntimeError(PLATFORM_ERROR)
    run(CARGO, TOOLCHAIN, TEST, LOCKED, LIBRARY)
    tag: str = version()
    binary: Path = build_binary(verification_env()).with_suffix(
        # Windows resolves executables by suffix.
        EXT if host == WIN_TARGET else EMPTY
    )
    folder: Path = Path(NATIVE_FOLDER)
    folder.mkdir()
    bundle: Path = folder / f"{BINARY}-{tag}-{host}{TAR_SUFFIX}"
    write_archive(binary, bundle)
    with tempfile.TemporaryDirectory() as scratch:
        # Exercise the exact archived bytes through both supported command names.
        root: Path = Path(scratch)
        create_checksum(root / CHECKSUM_FILE, bundle)
        payload: Path = extract_verified(root, bundle)
        verify_entry_points(payload, binary.suffix, tag)


def verify_entry_points(payload: Path, suffix: str, tag: str) -> None:
    # Windows requires the executable suffix on both entry points.
    # boring:reason[24] Two executable names share the same verified payload.
    # boring:reason[26] Two executable names share the same verified payload.
    for name in (BINARY, SHORT):
        # Use a fresh executable path for each name.
        command: Path = payload.with_name(name + suffix)
        # macOS already extracted the long command name in place.
        # boring:reason[25] The extracted long name already exists on macOS.
        if command != payload:
            # A new link cannot overwrite an existing executable.
            command.hardlink_to(payload)
        installation.verify_version(command, tag, verification_env())
        run(str(command), CHECK_CMD, PATCH_ONLY, RULE_FLAG, LITERAL_RULE)


def publish_native(repo: str, record: dict, tag: str, folder: Path) -> None:
    location: str | None = os.environ.get(NATIVE_DIR)
    # Standalone Linux releases can still verify older single-asset drafts.
    if location is None:
        # Platform artifacts are supplied by the matrix workflow.
        return
    # Both targets must be present and byte-identical on retry.
    # boring:reason[24] The release has two additional native targets.
    # boring:reason[26] The release has two additional native targets.
    for target in (MAC_TARGET, WIN_TARGET):
        # Each archive has its own checksum so the Linux installer stays compatible.
        bundle: Path = Path(location) / f"{BINARY}-{tag}-{target}{TAR_SUFFIX}"
        sums: Path = bundle.with_name(bundle.name + DIGEST_SUFFIX)
        create_checksum(sums, bundle)
        verify_pair(repo, record, folder, bundle, sums)


def verify_pair(
    repo: str, record: dict, folder: Path, bundle: Path, sums: Path
) -> None:
    assets: dict[str, dict] = release_assets(repo, record[ID])
    # Verify remote assets by ID even if an earlier attempt uploaded them.
    # boring:reason[24] Each platform requires an archive and its matching digest.
    # boring:reason[26] Each platform requires an archive and its matching digest.
    for asset in (bundle, sums):
        # Never replace an existing asset during a retry.
        # boring:reason[25] Retries must skip uploaded files.
        if asset.name not in assets:
            # Capture the ID assigned to this upload.
            upload_asset(record, asset)
            assets = release_assets(repo, record[ID])
        downloaded: Path = folder / asset.name
        download_asset(repo, assets[asset.name], downloaded)
        # Compare complete content before publishing the draft.
        # boring:reason[25] Any byte mismatch must block publication.
        if not filecmp.cmp(asset, downloaded, shallow=False):
            # Preserve the conflicting draft for investigation.
            raise RuntimeError(CHECKSUM_MISMATCH)


def publish_release(tag: str) -> None:
    repo: str = os.environ[REPOSITORY]
    sha: str = source_sha()
    filename: str = f"boring-linter-{tag}-x86_64-unknown-linux-gnu.tar.gz"
    record: dict | None = release_record(repo, tag)
    # A retry of a published release may verify it but must never modify assets.
    if record and record[DRAFT] is False:
        # Use a fresh directory so local build artifacts cannot satisfy verification.
        with tempfile.TemporaryDirectory(prefix=PUBLISHED_PREFIX) as location:
            # Fetch the public assets again even when no upload is needed.
            published_assets(repo, tag, Path(location), filename)
        summary(f"GitHub Release {tag} already published; skipped: {record[HTML_URL]}")
        return
    # Validate the pinned commit immediately before creating or resuming a draft.
    if capture(GH, API, f"repos/{repo}/commits/{tag}", JQ, COMMIT_SHA) != sha:
        # A moved tag cannot safely reuse the selected source checkout.
        raise RuntimeError(f"version {tag} no longer points at {sha}")
    # Only a missing record permits draft creation.
    if record is None:
        # The list endpoint need not expose a draft immediately after creation.
        # Continue using the ID returned by the create endpoint.
        record = json.loads(
            capture(
                GH,
                API,
                METHOD,
                POST,
                f"repos/{repo}/releases",
                FIELD,
                f"tag_name={tag}",
                FIELD,
                f"target_commitish={sha}",
                FIELD,
                f"name={tag}",
                TYPED_FIELD,
                PRIVATE,
                TYPED_FIELD,
                AUTO_NOTES,
            )
        )
    # Only an explicit private draft can receive missing assets.
    if record is None or record[DRAFT] is not True:
        # Stop on a malformed creation response or unexpected publication state.
        raise RuntimeError(f"cannot safely resume draft {tag} for {sha}")
    existing: dict[str, dict] = release_assets(repo, record[ID])
    with tempfile.TemporaryDirectory(prefix=RELEASE_PREFIX) as location:
        # Keep the original, draft download and public download in separate directories.
        folder: Path = Path(location)
        bundle: Path = folder / filename
        sums: Path = folder / CHECKSUM_FILE
        # Resume a partial upload by reusing the remote archive.
        if filename in existing:
            # Download by asset ID to preserve the original published bytes.
            download_asset(repo, existing[filename], bundle)
        else:
            # Build only when the draft has no archive.
            make_archive(bundle)
        # A checksum uploaded by an earlier attempt must also be verified.
        if CHECKSUM_FILE in existing:
            # A remote checksum takes precedence over a newly generated one.
            download_asset(repo, existing[CHECKSUM_FILE], sums)
        else:
            # Create a missing checksum from the selected bundle.
            create_checksum(sums, bundle)
        verify_download(folder, bundle, tag)
        # Upload only after the pair has passed verification, including on retries.
        if filename not in existing:
            # An existing archive is immutable.
            upload_asset(record, bundle)
        # An interrupted run may have uploaded only the archive.
        if CHECKSUM_FILE not in existing:
            # Publish the checksum for the exact verified bytes.
            upload_asset(record, sums)
        # Download the actual uploaded assets before exposing the draft.
        draft: Path = folder / DRAFT_FOLDER
        draft.mkdir()
        assets: dict[str, dict] = release_assets(repo, record[ID])
        download_asset(repo, assets[filename], draft / filename)
        download_asset(repo, assets[CHECKSUM_FILE], draft / CHECKSUM_FILE)
        binary: Path = verify_download(draft, draft / filename, tag)
        verify_native_tools(binary)
        publish_native(repo, record, tag, draft)
        summary(f"Native tool regressions passed for downloaded draft {tag}.")
        run(
            GH,
            API,
            METHOD,
            PATCH,
            f"repos/{repo}/releases/{record[ID]}",
            FIELD,
            f"tag_name={tag}",
            TYPED_FIELD,
            PUBLIC,
            SILENT,
        )
        delivered: Path = folder / PUBLISHED_FOLDER
        delivered.mkdir()
        published_assets(repo, tag, delivered, filename)
    summary(
        f"Published and verified GitHub Release {tag}: https://github.com/{repo}/releases/tag/{tag}"
    )


def pin_version(tag: str) -> None:
    repo: str = os.environ[REPOSITORY]
    sha: str = os.environ[SHA]
    ref: str = f"refs/tags/{tag}"
    matches: list[dict] = json.loads(
        capture(GH, API, f"repos/{repo}/git/matching-refs/tags/{tag}")
    )
    # A prefix match can refer to a different patch version.
    # Require an exact ref match even when other tags share the prefix.
    exists: bool = any(map(lambda match: match[REF] == ref, matches))
    # Existing tags are immutable even when another commit requested the same version.
    if not exists:
        # Create a new tag without overwriting an existing pin.
        run(
            GH,
            API,
            METHOD,
            POST,
            f"repos/{repo}/git/refs",
            FIELD,
            f"ref={ref}",
            FIELD,
            f"sha={sha}",
            SILENT,
        )
    pinned: str = capture(GH, API, f"repos/{repo}/commits/{tag}", JQ, COMMIT_SHA)
    # Only a complete Git commit ID can be passed to the release checkout.
    if not re.fullmatch(SHA_PATTERN, pinned):
        # Reject abbreviated or malformed API responses before writing step outputs.
        raise RuntimeError(f"invalid pinned commit: {pinned!r}")
    # Another commit may already have reserved this version.
    if pinned != sha:
        # Explain why the workflow will use a different source commit.
        summary(
            f"{tag} remains pinned to {pinned}. Reuse that source for any unfinished publication."
        )
    with os.fdopen(
        os.open(os.environ[OUTPUT], os.O_WRONLY | os.O_APPEND), APPEND, encoding=UTF8
    ) as output:
        # Pass the resolved source and tag to downstream jobs together.
        output.write(f"source_sha={pinned}\nrelease_tag={tag}\n")


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    # boring:reason[24] argparse validates and displays the two supported delivery stages.
    parser.add_argument(CHANNEL, choices=[PIN, RELEASE])
    args: argparse.Namespace = parser.parse_args()
    deliver(args.channel)


def deliver(channel: str) -> None:
    # Only main can create tags or publish releases.
    if os.environ.get(GITHUB_REF) != MAIN_REF:
        # Fail closed when the branch context is missing or unexpected.
        raise RuntimeError(MAIN_ONLY)
    tag: str = version()
    # Pinning happens before the separate release job checks out its source.
    if channel == PIN:
        # Reserve the version without building or uploading assets.
        pin_version(tag)
    else:
        # Resume publishing from the source selected by the pin job.
        publish_release(tag)


# Importing this module for local regression tests must never publish.
if __name__ == ENTRY:
    main()
