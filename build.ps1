# Builds Reeve on Windows into dist\. Needs Rust (MSVC toolchain), Node 22+ and pnpm.
#
#   .\build.ps1            # dist\reeve.exe
#   .\build.ps1 -Bundle    # also the .msi and setup .exe installers
param([switch]$Bundle)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

pnpm install --frozen-lockfile
if ($Bundle) { pnpm tauri build } else { pnpm tauri build --no-bundle }
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item src-tauri\target\release\reeve.exe dist\ -Force
if ($Bundle) {
  Get-ChildItem src-tauri\target\release\bundle -Recurse -Include *.msi, *-setup.exe | Copy-Item -Destination dist\ -Force
}
Get-ChildItem dist | Format-Table Name, Length
