#!/usr/bin/env bash
set -euo pipefail

repository=jcfangc/boring-linter
install_dir=${BORING_LINTER_INSTALL_DIR:-"$HOME/.local/bin"}

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
    Darwin-arm64) target=aarch64-apple-darwin ;;
    *) printf 'Unsupported platform.\n' >&2; exit 1 ;;
esac
release="https://github.com/$repository/releases"
version=${BORING_LINTER_VERSION:-}
if [[ -z $version ]]; then
    # Resolve latest once so the archive and checksum always share a tag.
    url=$(curl -qfsSL -o /dev/null -w '%{url_effective}' "$release/latest")
    version=${url##*/}
fi
if [[ ! $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    printf 'Invalid release version: %s\n' "$version" >&2
    exit 1
fi

archive="boring-linter-${version}-${target}.tar.gz"
sums=SHA256SUMS
if [[ $target == aarch64-apple-darwin ]]; then
    sums="$archive.sha256"
fi
work_dir=$(mktemp -d)
staged=
cleanup() {
    if [[ -n $staged ]]; then
        rm -f -- "$staged"
    fi
    rm -f -- "$work_dir/$archive" "$work_dir/$sums" "$work_dir/boring-linter"
    rmdir "$work_dir"
}
trap cleanup EXIT

# Only download the selected platform and its matching digest.
for asset in "$archive" "$sums"; do
    # Refuse partial downloads before opening the archive.
    curl -qfsSL "$release/download/$version/$asset" -o "$work_dir/$asset"
done
(
    cd "$work_dir"
    checksum=$(< "$sums")
    if [[ ! $checksum =~ ^([0-9a-f]{64})[[:blank:]]{2}(.+)$ || ${BASH_REMATCH[2]} != "$archive" ]]; then
        printf 'SHA256SUMS does not identify %s.\n' "$archive" >&2
        exit 1
    fi
    if [[ $target == aarch64-apple-darwin ]]; then
        shasum -a 256 -c "$sums"
    else
        sha256sum --check --strict "$sums"
    fi
    tar -xOzf "$archive" boring-linter > boring-linter
)
chmod 755 "$work_dir/boring-linter"
if [[ $("$work_dir/boring-linter" --version) != "boring-linter ${version#v}" ]]; then
    printf 'Downloaded binary does not match %s.\n' "$version" >&2
    exit 1
fi

mkdir -p -- "$install_dir"
alias_path="$install_dir/boring"
if [[ -e $alias_path || -L $alias_path ]]; then
    if [[ ! -L $alias_path || $(readlink "$alias_path") != boring-linter ]]; then
        printf 'Existing command at %s. Leave it in place and use boring-linter.\n' "$alias_path" >&2
        alias_path=
    fi
fi
staged=$(mktemp -- "$install_dir/.boring-linter.XXXXXX")
install -m 755 -- "$work_dir/boring-linter" "$staged"
if [[ $target == aarch64-apple-darwin ]]; then
    [[ ! -d $install_dir/boring-linter ]]
    mv -fh "$staged" "$install_dir/boring-linter"
else
    mv -fT -- "$staged" "$install_dir/boring-linter"
fi
staged=
if [[ -n $alias_path && ! -L $alias_path ]]; then
    ln -s -- boring-linter "$alias_path"
fi
printf 'Installed boring-linter %s at %s/boring-linter\n' "${version#v}" "$install_dir"
