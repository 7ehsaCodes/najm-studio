# Builds the Windows installer and refuses it if it reveals the build machine.
# Works with Windows PowerShell 5.1 and PowerShell 7.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

Push-Location -LiteralPath $root
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $env:Path = "$(Join-Path $HOME '.cargo\bin');$env:Path"
    }
    # Source paths compiled into the binary become neutral names instead of local folders.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $HOME '.rustup' }
    $remaps = @(
        "--remap-path-prefix=$root=studio",
        "--remap-path-prefix=$cargoHome=cargo",
        "--remap-path-prefix=$rustup=rustup",
        "--remap-path-prefix=$HOME=home"
    )
    $env:CARGO_ENCODED_RUSTFLAGS = $remaps -join [char]0x1f

    & npm ci
    if ($LASTEXITCODE -ne 0) { throw 'npm ci failed.' }
    & npx tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw 'tauri build failed.' }

    # The app is its own installer: the published file is the release executable, renamed.
    $version = (Get-Content -Raw 'src-tauri\tauri.conf.json' | ConvertFrom-Json).version
    $publish = Join-Path $root 'src-tauri\target\release\publish'
    New-Item -ItemType Directory -Force -Path $publish | Out-Null
    Get-ChildItem -LiteralPath $publish -Filter '*.exe' | Remove-Item
    $setup = Join-Path $publish "NAJM-Studio-$version-x64-setup.exe"
    Copy-Item -LiteralPath 'src-tauri\target\release\najm-studio.exe' -Destination $setup
    $outputs = @(Get-Item -LiteralPath $setup)
    # The author's public name may appear (credits, DAX signature); a path to this machine may not.
    $user = Split-Path $HOME -Leaf
    $forbidden = @("\Users\$user", "/Users/$user", "\\Users\\$user", $HOME, $env:COMPUTERNAME) |
        Where-Object { $_ } | Select-Object -Unique
    foreach ($file in $outputs) {
        $bytes = [IO.File]::ReadAllBytes($file.FullName)
        $texts = @([Text.Encoding]::ASCII.GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes))
        foreach ($word in $forbidden) {
            foreach ($text in $texts) {
                if ($text.IndexOf($word, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
                    throw "$($file.Name) contains '$word'. Do not publish it."
                }
            }
        }
        $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
        Write-Host "OK  $($file.Name)  SHA256 $hash"
    }
} finally {
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
    Pop-Location
}
