$ErrorActionPreference = 'Stop'
$projectDir = Split-Path -Parent $PSScriptRoot
$toolsDir = Join-Path $projectDir 'tools'
New-Item -ItemType Directory -Path $toolsDir -Force | Out-Null
$headers = @{ 'User-Agent' = 'Cupos-PDD-Setup' }
Write-Host 'Consultando la publicacion estable oficial de Verus...'
$release = Invoke-RestMethod -Uri 'https://api.github.com/repos/verus-lang/verus/releases/latest' -Headers $headers
$asset = @($release.assets | Where-Object { $_.name -match 'x86-win\.zip$' })
if ($asset.Count -ne 1) {
    throw 'No se encontro un unico paquete Windows x86. Revisar https://github.com/verus-lang/verus/releases/latest'
}
$zipPath = Join-Path $toolsDir $asset[0].name
if (-not (Test-Path -LiteralPath $zipPath)) {
    Invoke-WebRequest -Uri $asset[0].browser_download_url -OutFile $zipPath
}
Expand-Archive -LiteralPath $zipPath -DestinationPath $toolsDir -Force
$verifier = @(Get-ChildItem -LiteralPath $toolsDir -Filter verus.exe -Recurse)
if ($verifier.Count -ne 1) { throw 'No se encontro un unico verus.exe tras descomprimir.' }
Write-Host "Publicacion descargada: $($release.tag_name)"
Write-Host "Verificador: $($verifier[0].FullName)"
$rustupCommand = Get-Command rustup -ErrorAction SilentlyContinue
$userRustup = Join-Path $env:USERPROFILE '.cargo\bin\rustup.exe'
if (-not $rustupCommand -and (Test-Path -LiteralPath $userRustup)) {
    $env:Path = "$(Split-Path -Parent $userRustup);$env:Path"
    $rustupCommand = Get-Command rustup -ErrorAction SilentlyContinue
}
if (-not $rustupCommand) {
    Write-Host 'Falta Rustup. Instalarlo desde https://rustup.rs/ y volver a ejecutar este script.'
    Write-Host 'Si el instalador solicita herramientas C++, conservar el mensaje para revisar los requisitos.'
    Start-Process 'https://rustup.rs/'
    exit 1
}
Write-Host 'Verus indicara si falta la version exacta de Rust. Ejecutar el comando que recomiende.'
& $verifier[0].FullName (Join-Path $projectDir 'src\cupos.rs')
exit $LASTEXITCODE
