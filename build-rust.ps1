$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
$oldPath = $env:PATH
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    # The Rust GNU host needs GCC when LLVM-MinGW also provides gcc.exe.
    if ((rustc -vV) -match 'host: .*windows-gnu$') {
        foreach ($compiler in Get-Command gcc.exe -All) {
            if ((& $compiler.Source --version) -match 'Free Software Foundation') {
                $env:PATH = "$(Split-Path $compiler.Source);$oldPath"
                break
            }
        }
    }
    # Keep local profile and checkout names out of embedded Rust panic locations.
    $flags = @("--remap-path-prefix=$env:USERPROFILE=/builder", "--remap-path-prefix=$PSScriptRoot=/src/eyebreak")
    if ($env:CARGO_HOME) { $flags += "--remap-path-prefix=$env:CARGO_HOME=/cargo" }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    cargo test --locked --release
    if ($LASTEXITCODE) { throw 'Tests failed' }
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Build failed' }
    New-Item -ItemType Directory -Force release\V1.0 | Out-Null
    Copy-Item -LiteralPath target\release\eyebreak.exe -Destination release\V1.0\EyeBreak.exe
    Write-Output 'Built release\V1.0\EyeBreak.exe'
} finally {
    $env:PATH = $oldPath
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}
