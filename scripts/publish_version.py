"""Publish a version once per channel, without overwriting published artifacts."""

import argparse
import gzip
import hashlib
import json
import os
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.parse
import urllib.request
from pathlib import Path

LEGACY_OCI = {
    "v0.1.0": "sha256:4485b137cba04e720558c9c725f7648fe9ce3c0a12dc06ce2bc19e5742f007cf",
}
DIGEST_PATTERN = re.compile(r"sha256:[0-9a-f]{64}")


def run(*args: str, env: dict[str, str] | None = None) -> None:
    subprocess.run(args, env=env, check=True)


def capture(*args: str) -> str:
    return subprocess.check_output(args, text=True).strip()

def source_sha() -> str:
    return os.environ.get("PUBLISHED_SOURCE_SHA") or os.environ["GITHUB_SHA"]


def version() -> str:
    with Path("Cargo.toml").open("rb") as manifest:
        tag = f"v{tomllib.load(manifest)['package']['version']}"
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise ValueError(f"unsupported release tag: {tag!r}")
    return tag


def summary(message: str) -> None:
    print(message, flush=True)
    if location := os.environ.get("GITHUB_STEP_SUMMARY"):
        with Path(location).open("a", encoding="utf-8") as output:
            output.write(message + "\n\n")


def image_digest(reference: str) -> str | None:
    command = ["docker", "buildx", "imagetools", "inspect", "--format", "{{json .Manifest}}", reference]
    result = subprocess.run(command, text=True, capture_output=True)
    if result.returncode:
        # Only a missing manifest permits publication. Auth, connectivity,
        # and permission errors abort instead of being treated as absence.
        if not result.stdout.strip() and result.stderr.strip() in {
            f"ERROR: {reference}: not found",
            f"ERROR: {reference}: manifest unknown",
        }:
            return None
        raise RuntimeError(f"cannot inspect {reference}: {result.stderr.strip()}")
    digest = json.loads(result.stdout)["digest"]
    if not DIGEST_PATTERN.fullmatch(digest):
        raise ValueError(f"invalid registry digest: {digest!r}")
    return digest


def verify_oci(reference: str, tag: str) -> None:
    run("docker", "pull", reference)
    if capture("docker", "run", "--rm", "--pull=never", "--network=none", reference, "--version") != f"boring-linter {tag[1:]}":
        raise RuntimeError("downloaded image version does not match the release tag")
    run(
        "cargo", "+1.92", "test", "--locked", "--tests",
        env=os.environ | {
            "BORING_LINTER_OCI_IMAGE": reference,
            "BORING_LINTER_TEST_RUNNER": str(Path("scripts/run_oci_case.py").resolve()),
        },
    )


def publish_oci(tag: str) -> None:
    image = os.environ["OCI_IMAGE_NAME"]
    published = f"{image}:{tag}"
    if digest := image_digest(published):
        verify_oci(f"{image}@{digest}", tag)
        summary(f"OCI {tag} already published at {image}@{digest}; skipped.")
        return
    if digest := LEGACY_OCI.get(tag):
        reference = f"{image}@{digest}"
        if image_digest(reference) != digest:
            raise RuntimeError(f"previously published OCI image unavailable: {reference}")
        summary(f"OCI {tag} was published before version tags at {reference}; skipped.")
        return
    sha = source_sha()
    candidate = f"{image}:sha-{sha}"
    digest = image_digest(candidate)
    if digest is None:
        run(
            "docker", "buildx", "build", "--platform", "linux/amd64", "--provenance=false", "--sbom=false",
            "--label", f"org.opencontainers.image.source={os.environ['GITHUB_SERVER_URL']}/{os.environ['GITHUB_REPOSITORY']}",
            "--label", f"org.opencontainers.image.revision={sha}",
            "--label", f"org.opencontainers.image.version={tag[1:]}",
            "--tag", candidate, "--output", "type=registry,oci-mediatypes=true", ".",
        )
        digest = image_digest(candidate)
        if digest is None:
            raise RuntimeError(f"candidate unavailable after push: {candidate}")
    reference = f"{image}@{digest}"
    verify_oci(reference, tag)
    if image_digest(published) is not None:
        raise RuntimeError(f"OCI {tag} appeared while verifying; refusing to overwrite it")
    run("docker", "buildx", "imagetools", "create", "--prefer-index=false",
        "--tag", published, "--tag", f"{image}:latest", reference)
    if image_digest(published) != digest:
        raise RuntimeError(f"version tag does not match the verified digest: {published}")
    summary(f"Published and verified OCI {tag} at {reference}.")


def release_record(repo: str, tag: str) -> dict[str, object] | None:
    records = json.loads(capture("gh", "api", "--paginate", "--slurp", f"repos/{repo}/releases?per_page=100"))
    matches = [
        item for page in records for item in page
        if item["tag_name"] == tag
        or (item["draft"] and item["tag_name"].startswith("untagged-") and item["name"] == tag)
    ]
    if len(matches) > 1:
        raise RuntimeError(f"multiple GitHub release records found for {tag}")
    return matches[0] if matches else None


def make_archive(output: Path) -> None:
    run("cargo", "+1.92", "build", "--locked", "--release")
    source = Path("target/release/boring-linter")
    with output.open("wb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", filename="", mtime=0) as compressed:
        with tarfile.open(fileobj=compressed, mode="w") as archive:
            info = tarfile.TarInfo("boring-linter")
            info.size = source.stat().st_size
            info.mode = 0o755
            with source.open("rb") as binary:
                archive.addfile(info, binary)


def checksum(archive: Path) -> str:
    with archive.open("rb") as data:
        return f"{hashlib.file_digest(data, 'sha256').hexdigest()}  {archive.name}\n"


def download_asset(repo: str, asset: dict[str, object], location: Path) -> None:
    with location.open("wb") as output:
        subprocess.run(
            ["gh", "api", "-H", "Accept: application/octet-stream", f"repos/{repo}/releases/assets/{asset['id']}"],
            stdout=output, check=True,
        )

def upload_asset(record: dict[str, object], asset: Path) -> None:
    template = record["upload_url"]
    if not isinstance(template, str):
        raise ValueError("release upload URL must be a string")
    base = template.split("{", 1)[0]
    parsed = urllib.parse.urlsplit(base)
    if parsed.scheme != "https" or parsed.netloc != "uploads.github.com":
        raise ValueError("unexpected GitHub asset upload host")
    url = base + "?" + urllib.parse.urlencode({"name": asset.name})
    request = urllib.request.Request(
        url,
        data=asset.read_bytes(),
        method="POST",
        headers={
            "Authorization": f"Bearer {os.environ['GH_TOKEN']}",
            "Content-Type": "application/octet-stream",
            "Accept": "application/vnd.github+json",
        },
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        if response.status != 201:
            raise RuntimeError(f"unexpected GitHub asset upload response: {response.status}")


def verify_download(directory: Path, bundle: Path, tag: str) -> None:
    sums = directory / "SHA256SUMS"
    if sums.read_text(encoding="ascii") != checksum(bundle):
        raise RuntimeError("downloaded archive does not match SHA256SUMS")
    binary_path = directory / "boring-linter"
    with tarfile.open(bundle, "r:gz") as archive:
        members = archive.getmembers()
        if len(members) != 1 or members[0].name != binary_path.name or not members[0].isfile():
            raise RuntimeError("unexpected release archive contents")
        extracted = archive.extractfile(members[0])
        if extracted is None:
            raise RuntimeError("release archive has no binary")
        with extracted, binary_path.open("wb") as binary:
            shutil.copyfileobj(extracted, binary)
    binary_path.chmod(0o755)
    if capture(str(binary_path), "--version") != f"boring-linter {tag[1:]}":
        raise RuntimeError("downloaded binary version does not match release tag")
    run(
        "cargo", "+1.92", "test", "--locked", "--tests",
        env=os.environ | {"BORING_LINTER_TEST_RUNNER": str(binary_path)},
    )


def published_assets(repo: str, tag: str, folder: Path, filename: str) -> None:
    run("gh", "release", "download", tag, "--repo", repo, "--dir", str(folder),
        "--pattern", filename, "--pattern", "SHA256SUMS")
    verify_download(folder, folder / filename, tag)


def publish_release(tag: str) -> None:
    repo = os.environ["GITHUB_REPOSITORY"]
    sha = source_sha()
    filename = f"boring-linter-{tag}-x86_64-unknown-linux-gnu.tar.gz"
    record = release_record(repo, tag)
    if record and record["draft"] is False:
        with tempfile.TemporaryDirectory(prefix="boring-published-") as location:
            published_assets(repo, tag, Path(location), filename)
        summary(f"GitHub Release {tag} already published; skipped: {record['html_url']}")
        return
    if capture("gh", "api", f"repos/{repo}/commits/{tag}", "--jq", ".sha") != sha:
        raise RuntimeError(f"version {tag} no longer points at {sha}")
    if record is None:
        run("gh", "release", "create", tag, "--repo", repo, "--draft",
            "--verify-tag", "--target", sha, "--title", tag, "--generate-notes")
        record = release_record(repo, tag)
    if record is None or record["draft"] is not True:
        raise RuntimeError(f"cannot safely resume draft {tag} for {sha}")
    asset_records = json.loads(capture("gh", "api", f"repos/{repo}/releases/{record['id']}/assets"))
    existing = {item["name"]: item for item in asset_records}
    with tempfile.TemporaryDirectory(prefix="boring-release-") as location:
        folder = Path(location)
        bundle = folder / filename
        sums = folder / "SHA256SUMS"
        if filename in existing:
            download_asset(repo, existing[filename], bundle)
        else:
            make_archive(bundle)
        if "SHA256SUMS" in existing:
            download_asset(repo, existing["SHA256SUMS"], sums)
        else:
            sums.write_text(checksum(bundle), encoding="ascii")
        verify_download(folder, bundle, tag)
        for asset in (bundle, sums):
            if asset.name not in existing:
                upload_asset(record, asset)
        # Download the actual uploaded assets before exposing the draft.
        draft = folder / "draft-download"
        draft.mkdir()
        uploaded = json.loads(capture("gh", "api", f"repos/{repo}/releases/{record['id']}/assets"))
        assets = {item["name"]: item for item in uploaded}
        for name in (filename, "SHA256SUMS"):
            download_asset(repo, assets[name], draft / name)
        verify_download(draft, draft / filename, tag)
        run("gh", "api", "--method", "PATCH", f"repos/{repo}/releases/{record['id']}",
            "-f", f"tag_name={tag}", "-F", "draft=false", "--silent")
        delivered = folder / "published-download"
        delivered.mkdir()
        published_assets(repo, tag, delivered, filename)
    summary(f"Published and verified GitHub Release {tag}: https://github.com/{repo}/releases/tag/{tag}")


def pin_version(tag: str) -> None:
    repo = os.environ["GITHUB_REPOSITORY"]
    sha = os.environ["GITHUB_SHA"]
    ref = f"refs/tags/{tag}"
    matches = json.loads(capture("gh", "api", f"repos/{repo}/git/matching-refs/tags/{tag}"))
    if not any(match["ref"] == ref for match in matches):
        run("gh", "api", "--method", "POST", f"repos/{repo}/git/refs", "-f", f"ref={ref}", "-f", f"sha={sha}", "--silent")
    pinned = capture("gh", "api", f"repos/{repo}/commits/{tag}", "--jq", ".sha")
    if not re.fullmatch(r"[0-9a-f]{40}", pinned):
        raise RuntimeError(f"invalid pinned commit: {pinned!r}")
    if pinned != sha:
        summary(f"{tag} remains pinned to {pinned}. Reuse that source for any unfinished publication.")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"source_sha={pinned}\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("channel", choices=["pin", "oci", "release"])
    args = parser.parse_args()
    if os.environ.get("GITHUB_REF") != "refs/heads/main":
        raise RuntimeError("publishing is only allowed from main")
    tag = version()
    if args.channel == "pin":
        pin_version(tag)
    elif args.channel == "oci":
        publish_oci(tag)
    else:
        publish_release(tag)


if __name__ == "__main__":
    main()
