#requires -Version 7.0
# Build only. The optional download is data for a static decoder, never executed.
param([switch]$Fetch, [switch]$VerifyOnly)
$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$builds = Join-Path $project 'builds'
$cache = Join-Path $builds 'usb-research'
$folder = Join-Path $cache 'verified'
$compiler = Join-Path $env:SystemRoot 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
$source = Join-Path $project 'installer/Controller.cs'
$output = Join-Path $builds 'Controller.exe'
$archiveHash = '38cad6d4432b52d5bb9409d9ad03b72fdffc4ada4cd3a48fbeca1a2752a8518a'
$url = 'https://github.com/vadimgrn/usbip-win2/releases/download/v.0.9.8.1/USBip-0.9.8.1-x64.exe'

$expected=[ordered]@{
 'usbip2_filter.cat'='F259D60BDB5AD9D7A976418BFC9156B788DFCEC9B67C8D05D036EB03FB18FFE1'
 'usbip2_filter.inf'='B7FE01B04793D2F83CF3407601F2C835F1A10C2618E32A52C8FDEF1DA6B79BFF'
 'usbip2_filter.sys'='B93A5FC3C23D56F9B49634742374E32F269E53F764CAA2D5FCB43E3259F7ECED'
 'usbip2_ude.cat'='84DD6CC5985857ADF1514A9EE202210FF3EE1384C9BE40FD49D6810E23E25F3A'
 'usbip2_ude.inf'='1AE9E8DC497929DE1A6BE1291AE1DCA6A19E7FD6C0351E8C266F65DD91F15073'
 'usbip2_ude.sys'='ABD4FC43DCE40E027E4ACC884CBFE92433E026206F6565C5EE5284A39441169A'
}
function Test-Bundle([string]$dir) {
    if(@(Get-ChildItem -LiteralPath $dir -Force).Count -ne 6){throw 'Contenu inattendu'}
    foreach($name in $expected.Keys){
        $item=Get-Item -LiteralPath (Join-Path $dir $name)
        if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Get-FileHash -LiteralPath $item.FullName).Hash -ne $expected[$name]){throw "Hash $name"}
        if($item.Extension -ne '.inf'){
            $cert=Get-AuthenticodeSignature -LiteralPath $item.FullName
            if($cert.Status -ne 'Valid' -or $cert.SignerCertificate.Subject -notmatch '^CN=Microsoft Windows Hardware Compatibility Publisher,'){throw "Signature $name"}
        }
    }
}

foreach ($path in $builds, $cache, $folder, $output) {
    if ((Test-Path -LiteralPath $path) -and
        ((Get-Item -Force -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Chemin redirigé interdit : $path"
    }
}
if (!(Test-Path -LiteralPath $folder)) {
    if (!$Fetch) { throw 'Paquet absent. Utiliser pwsh -File tools/PrepareController.ps1 -Fetch avec Python 3.' }
    $python = @(Get-Command python -CommandType Application -ErrorAction Stop)[0].Source
    [void][IO.Directory]::CreateDirectory($cache)
    $scratch = Join-Path $cache ("extract-" + [guid]::NewGuid().ToString('N'))
    $archive = Join-Path $scratch 'upstream.bin'
    $staging = Join-Path $scratch 'payload'
    [void][IO.Directory]::CreateDirectory($staging)
    try {
        Invoke-WebRequest -Uri $url -OutFile $archive -TimeoutSec 180
        if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $archiveHash) {
            throw 'Empreinte de la distribution usbip-win2 inattendue.'
        }
        # Offsets for the pinned x64 package only. Python standard library in isolated mode.
        @'
import hashlib, lzma, pathlib, sys
archive = pathlib.Path(sys.argv[1]).read_bytes()
if hashlib.sha256(archive).hexdigest() != '38cad6d4432b52d5bb9409d9ad03b72fdffc4ada4cd3a48fbeca1a2752a8518a':
    sys.exit("Unexpected installer, expected USBip 0.9.8.1 x64")
target = pathlib.Path(sys.argv[2])
decoder = lzma.LZMADecompressor(format=lzma.FORMAT_RAW,
    filters=[dict(id=lzma.FILTER_LZMA2, dict_size=8<<20)])
data = decoder.decompress(archive[24694559:], max_length=246973)
if not decoder.eof or len(data) != 246972:
    sys.exit("Incomplete Inno 7 stream")

def decode_pe(encoded):
    # Inno Setup's relative CALL/JMP compression transform, per 64 KiB block.
    out = bytearray(encoded)
    for start in range(0, len(out), 65536):
        i = start
        while i+5 <= min(start+65536, len(out)):
            if out[i] not in (0xe8, 0xe9):
                i += 1
                continue
            i += 5
            if out[i-1] in (0, 255):
                rel = (int.from_bytes(out[i-4:i-1], 'little') - i) & 0xffffff
                out[i-4:i-1] = rel.to_bytes(3, 'little')
                if rel & 0x800000:
                    out[i-1] ^= 255
    return out

for name, begin, pe, end in [('filter', 0, 13476, 75404), ('ude', 75404, 89772, len(data))]:
    inf = begin + 4 + int.from_bytes(data[begin+2:begin+4], 'big')
    for ext, raw in [('cat', data[begin:inf]), ('inf', data[inf:pe]), ('sys', decode_pe(data[pe:end]))]:
        (target / ('usbip2_' + name + '.' + ext)).write_bytes(raw)
'@ | & $python -I - $archive $staging
        if ($LASTEXITCODE) { throw 'Extraction usbip-win2 refusée.' }
        Test-Bundle $staging
        [IO.Directory]::Move($staging, $folder)
    } finally {

        [IO.File]::Delete($archive)
        if ([IO.Directory]::Exists($staging)) {
            foreach ($file in $expected.Keys) { [IO.File]::Delete((Join-Path $staging $file)) }
            [IO.Directory]::Delete($staging)
        }
        [IO.Directory]::Delete($scratch)
    }
}

Test-Bundle $folder
Write-Host 'usbip-win2 0.9.8.1 x64 : 6 SHA-256 et 4 signatures Microsoft validés.'
if ($VerifyOnly) { return }
if (!(Test-Path -LiteralPath $compiler -PathType Leaf)) { throw 'Compilateur .NET Framework 4 x64 absent.' }
$tempDir = Join-Path $builds ("controller-" + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($tempDir)
$tempExe = Join-Path $tempDir 'Controller.exe'
Push-Location -LiteralPath $folder
try {
    $resources = foreach ($file in $expected.Keys) { "/resource:$file,$file" }
    & $compiler /nologo /target:winexe /platform:x64 /optimize+ /debug- /utf8output /codepage:65001 "/out:$tempExe" @resources $source
    if ($LASTEXITCODE -ne 0) { throw 'Compilation du contrôleur impossible.' }
    [IO.File]::Move($tempExe, $output, $true)
} finally {
    Pop-Location
    [IO.File]::Delete($tempExe)
    [IO.Directory]::Delete($tempDir)
}
