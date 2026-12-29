function Test-Tool($n, $c, $a) {
    if (Get-Command $c -ErrorAction SilentlyContinue) {
        $v = (& $c $a 2>&1 | Select-Object -First 1)
        Write-Host "OK       $n  $v"
    } else {
        Write-Host "MISSING  $n"
    }
}

function Test-Folder($n, $p) {
    if ($p -and (Test-Path $p)) { Write-Host "OK       $n" } else { Write-Host "MISSING  $n" }
}

Test-Tool "Git" "git" "--version"
Test-Tool "Node" "node" "--version"
Test-Tool "npm" "npm" "--version"
Test-Tool "Rust" "rustc" "--version"
Test-Tool "Cargo" "cargo" "--version"
Test-Tool "Claude Code" "claude" "--version"
Test-Tool "gitleaks" "gitleaks" "version"

$w = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$b = $null
if (Test-Path $w) {
    $b = & $w -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1
}
Test-Folder "C++ Build Tools" $b
Write-Host ""
Write-Host "Android, only for phase 5"
Test-Folder "Android SDK" $env:ANDROID_HOME
Test-Folder "Android NDK" $env:NDK_HOME
Test-Folder "Java" $env:JAVA_HOME
