#requires -Version 7.4
[CmdletBinding(DefaultParameterSetName='Sign')]
param(
    [Parameter(Mandatory,ParameterSetName='Sign')][string]$Setup,
    [Parameter(Mandatory,ParameterSetName='Init')][switch]$Initialize,
    [string]$Key
)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
if(!$Key){$Key=Join-Path $root 'builds/update-key.dpapi'}
$rsa=[Security.Cryptography.RSA]::Create(3072)
try {
    if ($Initialize) {
        # A fork must embed its own public key and use its own release URLs.
        [void][IO.Directory]::CreateDirectory((Split-Path $key))
        $protected=[Security.Cryptography.ProtectedData]::Protect($rsa.ExportPkcs8PrivateKey(),$null,'CurrentUser')
        $file=[IO.File]::Open($key,'CreateNew','Write','None')
        try { $file.Write($protected) } finally { $file.Dispose() }
        return [Convert]::ToBase64String($rsa.ExportSubjectPublicKeyInfo())
    }
    $private=[Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($key),$null,'CurrentUser')
    try { $rsa.ImportPkcs8PrivateKey($private,[ref]$null) } finally { [Array]::Clear($private) }
    $publicKey=[Convert]::ToBase64String($rsa.ExportSubjectPublicKeyInfo())
    if (!(Get-Content "$root/rust/src/update.rs" -Raw).Contains('"' + $publicKey + '"')) { throw 'Wrong release key' }
    $version=[regex]::Match((Get-Content "$root/rust/Cargo.toml" -Raw),'(?m)^version = "([^"]+)"').Groups[1].Value
    $exe=Get-Item -LiteralPath $Setup
    if ($exe.Name -cne 'MicFilter-Setup.exe' -or $exe.Length -gt 200MB -or $exe.Length -lt 1MB -or
        $version -notmatch '^\d+\.\d+\.\d+$' -or $exe.Directory.Name -cne "MicFilter-$version-direct") { throw 'Check release path, name and size' }
    $hash=(Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash
    $payload="MicFilter.win-x64 $version $hash"
    $signature=$rsa.SignData([Text.Encoding]::ASCII.GetBytes($payload),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pss)
    $output=Join-Path $exe.Directory.FullName 'MicFilter.update'
    [IO.File]::WriteAllText($output,$payload+' '+[Convert]::ToBase64String($signature))
    Get-FileHash -LiteralPath $output
} finally { $rsa.Dispose() }
