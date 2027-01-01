# Install the two commands from an authenticated GitHub release.
$ErrorActionPreference = 'Stop'
$repo = 'jcfangc/boring-linter'
$tag = $env:BORING_LINTER_VERSION
if (!$tag) { $tag = gh release view --repo $repo --json tagName --jq .tagName }
if ($tag -cnotmatch '^v[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Invalid version' }
$dir = $env:BORING_LINTER_INSTALL_DIR
if (!$dir) { $dir = Join-Path $HOME '.local/bin' }
$archive = "boring-linter-$tag-x86_64-pc-windows-msvc.tar.gz"
$temp = [IO.Directory]::CreateTempSubdirectory()
Push-Location $temp.FullName
try {
    gh release download $tag --repo $repo --pattern $archive --pattern "$archive.sha256"
    if ($LASTEXITCODE) { throw 'Download failed' }
    $hash = (Get-FileHash -Algorithm SHA256 $archive).Hash
    if ((Get-Content "$archive.sha256" -Raw).Trim() -ne "$hash  $archive") { throw 'Checksum mismatch' }
    tar -xzf $archive boring-linter
    if ($LASTEXITCODE) { throw 'Extraction failed' }
    [IO.File]::Move("$PWD/boring-linter", "$PWD/boring-linter.exe")
    if ((& ./boring-linter.exe --version) -ne "boring-linter $($tag.Substring(1))") { throw 'Version mismatch' }
    [IO.Directory]::CreateDirectory($dir) | Out-Null
    foreach ($name in 'boring-linter.exe','boring.exe') {
        $destination = Join-Path $dir $name
        [IO.File]::Copy("$PWD/boring-linter.exe", $destination, $false)
    }
} finally {
    Pop-Location
}
