#!/usr/bin/env bash
set -euo pipefail

repository=jcfangc/boring-linter
install_dir=${BORING_LINTER_INSTALL_DIR:-"$HOME/.local/bin"}

if [[ $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
    printf 'boring-linter currently provides a Linux x86-64 (glibc) binary.\n' >&2
    exit 1
fi
if ! command -v gh >/dev/null; then
    printf 'Install GitHub CLI and run gh auth login to access %s.\n' "$repository" >&2
    exit 1
fi

version=${BORING_LINTER_VERSION:-}
if [[ -z $version ]]; then
    version=$(gh release view --repo "$repository" --json tagName --jq .tagName)
fi
if [[ ! $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    printf 'Invalid release version: %s\n' "$version" >&2
    exit 1
fi

archive="boring-linter-${version}-x86_64-unknown-linux-gnu.tar.gz"
work_dir=$(mktemp -d)
staged=
cleanup() {
    if [[ -n $staged ]]; then
        rm -f -- "$staged"
    fi
    rm -rf -- "$work_dir"
}
trap cleanup EXIT

gh release download "$version" --repo "$repository" \
    --pattern "$archive" --pattern SHA256SUMS --dir "$work_dir"
(
    cd "$work_dir"
    checksum=$(< SHA256SUMS)
    if [[ ! $checksum =~ ^([0-9a-f]{64})[[:blank:]]{2}(.+)$ || ${BASH_REMATCH[2]} != "$archive" ]]; then
        printf 'SHA256SUMS does not identify %s.\n' "$archive" >&2
        exit 1
    fi
    printf '%s  %s\n' "${BASH_REMATCH[1]}" "$archive" | sha256sum --check --strict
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
    if [[ ! -L $alias_path || $(readlink -- "$alias_path") != boring-linter ]]; then
        printf 'Existing command at %s. Leave it in place and use boring-linter.\n' "$alias_path" >&2
        alias_path=
    fi
fi
staged=$(mktemp -- "$install_dir/.boring-linter.XXXXXX")
install -m 755 -- "$work_dir/boring-linter" "$staged"
mv -fT -- "$staged" "$install_dir/boring-linter"
staged=
if [[ -n $alias_path && ! -L $alias_path ]]; then
    ln -s -- boring-linter "$alias_path"
fi
printf 'Installed boring-linter %s at %s/boring-linter\n' "${version#v}" "$install_dir"
