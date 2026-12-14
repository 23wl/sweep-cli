param([switch]$RequireInstaller)

$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }

    New-Item -ItemType Directory -Force -Path dist | Out-Null
    Copy-Item target/release/sweep.exe dist/sweep.exe -Force
    Write-Host 'Built dist/sweep.exe'

    $compiler = (Get-Command iscc.exe -ErrorAction SilentlyContinue).Source
    if (-not $compiler) {
        $compiler = @(
            "$PSScriptRoot\target\inno\ISCC.exe"
            "$env:LOCALAPPDATA\Programs\Inno Setup *\ISCC.exe"
            "${env:ProgramFiles(x86)}\Inno Setup *\ISCC.exe"
            "$env:ProgramFiles\Inno Setup *\ISCC.exe"
        ) | ForEach-Object { Get-Item -Path $_ -ErrorAction SilentlyContinue } |
            Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
    if (-not $compiler) {
        $message = 'Install Inno Setup or add ISCC.exe to PATH to build sweep-setup.exe.'
        if ($RequireInstaller) { throw $message }
        Write-Warning $message
        return
    }

    $version = (cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json).packages[0].version
    if ($LASTEXITCODE -ne 0 -or -not $version) { throw 'Cannot read sweep version.' }
    & $compiler "/DAppVersion=$version" installer/sweep.iss
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed.' }
} finally {
    Pop-Location
}
