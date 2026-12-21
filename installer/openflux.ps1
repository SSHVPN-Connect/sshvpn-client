param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$base = 'https://raw.githubusercontent.com/p1neappleXpress/OpenFlux/v0.17.1'
$files = @(
    @('openflux.exe', 'https://github.com/p1neappleXpress/OpenFlux/releases/download/v0.17.1/openflux-windows-amd64.exe', '8DCF3AC44EFA32779A4F33DBED69CE2FF9D3F08B2118F3AB607BDE4A2ABE5A56'),
    @('OPENFLUX-LICENSE.txt', "$base/LICENSE", '3972DC9744F6499F0F9B2DBF76696F2AE7AD8AF9B23DDE66D6AF86C9DFB36986'),
    @('OPENFLUX-NOTICE.txt', "$base/NOTICE", 'B7C04A24BF8C490C84C375E006FE8F5A723632778A9AA85A6257CFA061806900'),
    @('OPENFLUX-COPYRIGHT.txt', "$base/COPYRIGHT", '8DFCDCA018F91844CA23F980F47D4834AB2365FEE5AF02970432A1789632CB22')
)
$directory = New-Item -ItemType Directory -Force -Path $Destination
foreach ($item in $files) {
    $out = Join-Path $directory.FullName $item[0]
    if ((Test-Path -LiteralPath $out) -and (Get-FileHash -LiteralPath $out).Hash -eq $item[2]) { continue }
    $tmp = Join-Path $directory.FullName ([guid]::NewGuid().ToString('N') + '.download')
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $item[1] -OutFile $tmp -TimeoutSec 180
        if ((Get-FileHash -LiteralPath $tmp).Hash -ne $item[2]) { throw "OpenFlux SHA-256 mismatch for $out" }
        Move-Item -LiteralPath $tmp -Destination $out -Force
    } finally {
        if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp }
    }
}
