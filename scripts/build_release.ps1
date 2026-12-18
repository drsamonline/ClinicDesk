param([string]$OutDir = "dist")
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$CliDir = Join-Path $RepoRoot "cli"
$GuiDir = Join-Path $RepoRoot "gui"

# Optional llvm-mingw fallback: used only when a clang for the gnullvm triple is found.
# Point $env:LLVM_MINGW_BIN at a custom install, otherwise PATH is searched.
$LlvmBin = if ($env:LLVM_MINGW_BIN) { $env:LLVM_MINGW_BIN } else {
    $found = Get-Command "x86_64-w64-mingw32-clang.exe" -ErrorAction SilentlyContinue
    if ($found) { Split-Path -Parent $found.Source } else { "" }
}
$LlvmClang = if ($LlvmBin) { Join-Path $LlvmBin "x86_64-w64-mingw32-clang.exe" } else { "" }
$TargetTriple = ""
if ($LlvmClang -and (Test-Path $LlvmClang)) {
    $env:PATH = "$LlvmBin;$(Join-Path $env:USERPROFILE '.cargoin');" + $env:PATH
    $env:CARGO_BUILD_TARGET = "x86_64-pc-windows-gnullvm"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $LlvmClang
    $TargetTriple = "x86_64-pc-windows-gnullvm"
}

Push-Location $CliDir
try {
    cargo build --release --bin clinicdesk --bin ClinicDesk_GUI
    if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed" }
} finally {
    Pop-Location
}

$ReleaseBinDir = if ($TargetTriple) { Join-Path $CliDir "target\$TargetTriple\release" } else { Join-Path $CliDir "target\release" }
$SuiteRoot = Join-Path $RepoRoot (Join-Path $OutDir "ClinicDesk_Local_Companion")
$StageCli = Join-Path $SuiteRoot "cli"
$StageGui = Join-Path $SuiteRoot "gui"

New-Item -ItemType Directory -Force -Path $StageCli, $StageGui | Out-Null
Copy-Item -Force (Join-Path $ReleaseBinDir "clinicdesk.exe") (Join-Path $StageCli "clinicdesk.exe")
Copy-Item -Force (Join-Path $ReleaseBinDir "ClinicDesk_GUI.exe") (Join-Path $StageGui "ClinicDesk_GUI.exe")
foreach ($item in @("app.py", "clinicdesk_store.py", "launch_gui.py", "Launch_ClinicDesk_GUI.bat", "requirements.txt")) {
    Copy-Item -Force (Join-Path $GuiDir $item) (Join-Path $StageGui $item)
}
Copy-Item -Recurse -Force (Join-Path $GuiDir "templates") (Join-Path $StageGui "templates")
Copy-Item -Recurse -Force (Join-Path $GuiDir "static") (Join-Path $StageGui "static")
foreach ($doc in @("README.md", "LICENSE", "DISCLAIMER.md", "PRIVACY.md")) {
    Copy-Item -Force (Join-Path $RepoRoot $doc) (Join-Path $SuiteRoot $doc)
}
Write-Output "Staged portable ClinicDesk Local Companion in $SuiteRoot"
