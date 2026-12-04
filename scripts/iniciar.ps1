$ErrorActionPreference = 'Stop'
$projectDir = Split-Path -Parent $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$verus = Join-Path $projectDir 'tools\verus-x86-win\verus.exe'
$source = Join-Path $projectDir 'src\servidor.rs'
$binary = Join-Path $projectDir 'cupos-web.exe'
$env:CUPOS_DATA = Join-Path $projectDir 'data\cupos.tsv'
& $verus --compile $source -o $binary
if ($LASTEXITCODE -ne 0) { throw 'La verificacion o compilacion fallo; no se iniciara el servidor.' }
Write-Host 'Abra http://127.0.0.1:8080 en su navegador. Ctrl+C para detener.'
& $binary
