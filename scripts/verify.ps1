param([switch]$Release)

# Full verification of the engine (crates/core) and the desktop app (src-tauri + src/web).
# Works with Windows PowerShell 5.1 and PowerShell 7.
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot

function Invoke-Tool {
    $tool, $rest = $args
    & $tool @rest
    if ($LASTEXITCODE -ne 0) {
        throw "$tool $($rest -join ' ') failed with exit code $LASTEXITCODE."
    }
}

Push-Location -LiteralPath $root
try {
    # Fall back to the default rustup location in a non-interactive shell.
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $cargoBin = Join-Path $HOME '.cargo\bin'
        if (Test-Path -LiteralPath (Join-Path $cargoBin 'cargo.exe') -PathType Leaf) {
            $env:Path = "$cargoBin;$env:Path"
        } else {
            throw 'Cargo was not found. Install the Windows Rust toolchain with rustup.'
        }
    }
    foreach ($lock in 'Cargo.lock', 'src-tauri/Cargo.lock', 'package-lock.json') {
        if (-not (Test-Path -LiteralPath $lock -PathType Leaf)) { throw "$lock is required." }
    }
    $app = 'src-tauri/Cargo.toml'

    Invoke-Tool npm ci
    Invoke-Tool npm test
    Invoke-Tool npm run build
    Invoke-Tool npm audit

    Invoke-Tool cargo fmt --all '--' --check
    Invoke-Tool cargo clippy --locked --workspace --all-targets '--' -D warnings
    Invoke-Tool cargo test --locked --workspace
    Invoke-Tool cargo fmt --all --manifest-path $app '--' --check
    Invoke-Tool cargo clippy --locked --all-targets --all-features --manifest-path $app '--' -D warnings
    Invoke-Tool cargo test --locked --lib --manifest-path $app
    if ($Release) {
        Invoke-Tool npx tauri build
    }
    if (Get-Command cargo-audit -ErrorAction SilentlyContinue) {
        Invoke-Tool cargo audit --file src-tauri/Cargo.lock
    } else {
        Write-Warning 'cargo-audit is not installed: the Rust advisory audit was skipped.'
    }
} finally {
    Pop-Location
}
