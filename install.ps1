# Installs bamboozle from its newest release on Windows.
#   irm https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.ps1 | iex
$ErrorActionPreference = 'Stop'
$repository = 'kobihikri/bamboozle'
$tag = if ($env:BAMBOOZLE_VERSION) { $env:BAMBOOZLE_VERSION } else { (Invoke-RestMethod "https://api.github.com/repos/$repository/releases/latest").tag_name }
$into = if ($env:BAMBOOZLE_DIR) { $env:BAMBOOZLE_DIR } else { Join-Path $env:LOCALAPPDATA 'bamboozle' }
$name = "bamboozle-$tag-x86_64-pc-windows-msvc"
$scratch = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Force $scratch, $into | Out-Null
try {
    Invoke-WebRequest "https://github.com/$repository/releases/download/$tag/$name.zip" -OutFile "$scratch\b.zip" -UseBasicParsing
    Expand-Archive "$scratch\b.zip" -DestinationPath $scratch -Force
    $exe = Get-ChildItem $scratch -Recurse -Filter bamboozle.exe | Select-Object -First 1
    Copy-Item $exe.FullName (Join-Path $into 'bamboozle.exe') -Force
} finally {
    Remove-Item $scratch -Recurse -Force -ErrorAction SilentlyContinue
}
$path = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($path -split ';') -notcontains $into) {
    [Environment]::SetEnvironmentVariable('Path', "$path;$into", 'User')
    $env:Path = "$env:Path;$into"
}
Write-Output "installed $(& (Join-Path $into 'bamboozle.exe') --version) into $into"
Write-Output 'run it with: bamboozle   (open a new terminal first if the command is not found)'
