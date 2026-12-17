param([string]$Exe="$PSScriptRoot/../builds/publish/MicFilter.exe")
$ErrorActionPreference='Stop'
$dir=New-Item -Type Directory (Join-Path $env:TEMP ("HushfinQA"+[guid]::NewGuid()))
$dest=New-Item -ItemType Directory -Path "$PSScriptRoot/../builds/results" -Force
$env:TEMP=$env:TMP=$dir.FullName
$p=Start-Process (Resolve-Path $Exe).Path -WorkingDirectory $dir.FullName -ArgumentList test -PassThru -WindowStyle Hidden
if(!$p.WaitForExit(45000)){throw "Test expiré dans $dir"}
Copy-Item "$dir/*.png","$dir/*.log" $dest -Force
Get-Content "$dir/test.log"
if($p.ExitCode -ne 0){throw "Code $($p.ExitCode) dans $dir"}
if($dir.Parent.FullName -eq [IO.Path]::GetDirectoryName($dir.FullName) -and $dir.Name -match '^HushfinQA[0-9a-f-]{36}$'){Remove-Item -LiteralPath $dir.FullName -Recurse -Force}
