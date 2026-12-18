#requires -Version 7.0
param([string]$Compiler, [switch]$Offline, [switch]$Package)
$ErrorActionPreference='Stop'
$env:DOTNET_CLI_TELEMETRY_OPTOUT='1'
$env:DOTNET_CLI_HOME="$PSScriptRoot/builds/cli"
$env:DOTNET_GENERATE_ASPNET_CERTIFICATE='false'
$env:DOTNET_ADD_GLOBAL_TOOLS_TO_PATH='false'
$buildRoot=Join-Path $PSScriptRoot 'builds'
$stage=Join-Path $buildRoot ("stage-"+[guid]::NewGuid())
$cleanStage=$false
$publish=Join-Path $buildRoot 'publish'

function Assert-LocalBuildPath([string]$Path) {
    $full=[IO.Path]::GetFullPath($Path)
    if(!$full.StartsWith($PSScriptRoot+'\',[StringComparison]::OrdinalIgnoreCase)){throw "Hors projet : $full"}
    $item=Get-Item -LiteralPath $full -Force
    if($item.FullName -ne $full -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){
        throw "Chemin redirigé : $full"
    }
}
function Remove-GeneratedTree([string]$Path) {
    if($Path -notin @("$PSScriptRoot\src\bin","$PSScriptRoot\src\obj",$stage)){throw "Dossier inattendu : $Path"}
    if(!(Test-Path -LiteralPath $Path)){return}
    Assert-LocalBuildPath (Split-Path $Path -Parent)
    Assert-LocalBuildPath $Path
    if(!(Test-Path -LiteralPath $Path -PathType Container)){throw "Dossier attendu : $Path"}
    $link=Get-ChildItem -LiteralPath $Path -Force -Recurse -Attributes ReparsePoint | Select-Object -First 1
    if($link){throw "Lien inattendu : $($link.FullName)"}
    Remove-Item -LiteralPath $Path -Recurse -Force
}
function New-SourceBundle {
    $files=@('src/MicFilter.csproj','src/packages.lock.json','installer/Setup.iss','installer/hero.bmp','installer/logo.bmp','tools/MakeIcon.ps1',
        'tools/RenderHero.cjs','tools/PrepareController.ps1','tools/SignUpdate.ps1','installer/Controller.cs','dependencies/USBip.txt','docs/installation/MicFilter-v2.html',
        'docs/readme/micfilter.svg','docs/readme/orbit.png','docs/readme/installation.png','docs/readme/signal.svg',
        'README.fr.md','docs/readme/micfilter-en.svg','docs/readme/orbit-en.png','docs/readme/settings-en.png',
        'docs/readme/signal-en.svg','docs/readme/setup-en.svg','docs/readme/setup-fr.svg',
        'docs/apercus/settings-fr.png','docs/apercus/tray.png',
        'assets/MicFilter.ico','Build.ps1','LICENSE','README.md','docs/Licences.md','docs/Essai.md','docs/Audio.md','docs/Validation.md','CHANGELOG.md','docs/Pilotes.md','docs/Pilotes-2026-12-17.md','docs/Recherche-autonome.md','docs/Controle-USB.md')
    $files+=@(Get-ChildItem -LiteralPath src -File -Filter '*.cs' -Force | Sort-Object Name | ForEach-Object {"src/$($_.Name)"})
    $files+=@(Get-ChildItem -LiteralPath src/VirtualDriver/DirectMic -File -Filter '*.cs' | Sort-Object Name | ForEach-Object {"src/VirtualDriver/DirectMic/$($_.Name)"})
    foreach($skin in 'seraphine','vesper-rose','vesper-lame'){
        $files+=@("docs/readme/$skin.png","docs/readme/$skin-en.png")
        foreach($part in '0','20','40','60','80','100','lace','mark'){
            $files+="assets/themes/$skin-$part.png"
            if($part -notin "lace","mark"){$files+="assets/themes/$skin-$part-96.png"}
        }
    }
    foreach($skin in 'vesper-dechue','seraphine-lame'){
        $files+=@("docs/readme/$skin.png","docs/readme/$skin-en.png")
        foreach($part in '0','20','40','60','80','100','wings'){$files+="assets/themes/$skin-$part.png"}
    }
    foreach($part in 'wing','halo','bow','dial','fill'){$files+="assets/themes/seraphine-motion-$part.png"}
    $bundle=Join-Path $stage 'AppSource.zip'
    $zip=[IO.Compression.ZipFile]::Open($bundle,'Create')
    try {
        foreach($path in $files){
            $source=Join-Path $PSScriptRoot $path
            Assert-LocalBuildPath $source
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$source,$path)
        }
    } finally {$zip.Dispose()}
    $zip=[IO.Compression.ZipFile]::OpenRead($bundle)
    try {
        if($zip.Entries.Count -ne $files.Count){throw 'Nombre de sources incorrect'}
        foreach($path in $files){
            $entry=$zip.GetEntry($path)
            if(!$entry){throw "Source absente : $path"}
            $stream=$entry.Open()
            try {$hash=(Get-FileHash -InputStream $stream -Algorithm SHA256).Hash} finally {$stream.Dispose()}
            if($hash -ne (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash){throw "Source altérée : $path"}
        }
    } finally {$zip.Dispose()}
    [IO.File]::Move($bundle,(Join-Path $buildRoot 'AppSource.zip'),$true)
}
function New-SkinPreview {
    $scratch=[IO.Directory]::CreateTempSubdirectory('MicFilterPreview-')
    $process=Start-Process -FilePath "$publish\MicFilter.exe" -ArgumentList '--preview' -WorkingDirectory $scratch.FullName -WindowStyle Hidden -PassThru -RedirectStandardError "$buildRoot/preview.err"
    try {
        if(!$process.WaitForExit(30000)){ $process.Kill(); throw 'Aperçu bloqué' }
        if($process.ExitCode -ne 0){throw "Aperçu en échec : $($process.ExitCode)"}
    } finally {$process.Dispose()}
    foreach($skin in 'orbit','seraphine','vesper-rose','vesper-lame','vesper-dechue','seraphine-lame'){
        $width,$height=if($skin -eq 'orbit'){410,275}elseif($skin -in 'vesper-dechue','seraphine-lame'){510,526}else{510,378}
        foreach($code in 'fr','en','es','de','it','pt','tr'){
            $name=if($skin -eq 'orbit'){
                if($code -eq 'fr'){'default'}else{$code}
            }elseif($code -eq 'fr'){$skin}else{"$skin-$code"}
            $leaf="skin-$name.bmp"
            $image=Join-Path $scratch.FullName $leaf
            if((Get-Item -LiteralPath $image).LinkType){throw 'Unexpected link'}
            $bytes=[IO.File]::ReadAllBytes($image)
            if($bytes.Length -lt 54 -or $bytes[0] -ne 66 -or $bytes[1] -ne 77 -or
                [BitConverter]::ToInt32($bytes,18) -ne $width -or [Math]::Abs([BitConverter]::ToInt32($bytes,22)) -ne $height){
                throw "Aperçu $leaf incorrect, dimensions attendues $width × $height"
            }
            $destination=Join-Path $buildRoot $leaf
            if(Test-Path -LiteralPath $destination){Assert-LocalBuildPath $destination}
            [IO.File]::Move($image,$destination,$true)
        }
    }
    $scratch.Delete()
}

Push-Location $PSScriptRoot
try {
    [void][IO.Directory]::CreateDirectory($buildRoot)
    Assert-LocalBuildPath $buildRoot
    Assert-LocalBuildPath "$PSScriptRoot\src"
    if(Test-Path builds/sdk/dotnet.exe){
        $env:DOTNET_ROOT="$PSScriptRoot/builds/sdk"
        $env:PATH="$env:DOTNET_ROOT;$env:PATH"
    }
    if((Get-FileHash dependencies/rnnoise_mono.dll).Hash -ne '02a4717d1d1b5140a7b1ed4d64d2fbed4af8838249f6777db5df183511928cb6'){throw 'VST non conforme'}
    if($Package){
        if(!$Compiler){$Compiler=(Get-Command ISCC.exe).Source}
        if((Get-FileHash dependencies/PluginSource.zip).Hash -ne '149e26979488d110479de3add5e901eb28841a60670e7bd42d94deb330e934eb'){throw 'Sources VST non conformes'}
    }
    Remove-GeneratedTree "$PSScriptRoot\src\bin"
    Remove-GeneratedTree "$PSScriptRoot\src\obj"
    [void](New-Item -ItemType Directory -Path $stage)
    $cleanStage=$true
    $output=Join-Path $stage 'publish'
    [void](New-Item -ItemType Directory -Path $output)
    $artifacts="-property:ArtifactsPath=$stage\dotnet"
    $restore=@('--locked-mode','--packages','builds/packages','-p:SelfContained=true',$artifacts)
    if($Offline){$restore+=@('--source','builds','-p:NuGetAudit=false')}
    dotnet restore src @restore
    if($LASTEXITCODE){throw 'Restauration'}
    dotnet publish src -c Release -r win-x64 --self-contained true --no-restore --artifacts-path "$stage\dotnet" -p:UseSharedCompilation=false -o $output
    if($LASTEXITCODE){throw 'Publication locale'}
    foreach($file in 'MicFilter.exe','MicFilter.dll','coreclr.dll','rnnoise_mono.dll'){
        if(!(Test-Path -LiteralPath "$output\$file" -PathType Leaf)){throw "Publication incomplète : $file"}
    }
    $old=Join-Path $stage 'old-publish'
    if(Test-Path -LiteralPath $publish){
        Assert-LocalBuildPath $publish
        [IO.Directory]::Move($publish,$old)
    }
    try { [IO.Directory]::Move($output,$publish) }
    catch {
        if(Test-Path -LiteralPath $old){
            $cleanStage=$false
            [IO.Directory]::Move($old,$publish)
            $cleanStage=$true
        }
        throw
    }
    if(!$Package){return}
    if((Get-FileHash dependencies/USBip.txt).Hash -ne '723572B1487231EDCC3A2594DA30961C693DA7A0D7B676CA718FE3391920B8CA'){throw 'Licence USBip inattendue'}
    & "$PSScriptRoot/tools/PrepareController.ps1" -Fetch:(!$Offline)
    $check=Start-Process "$buildRoot/Controller.exe" -ArgumentList '--check' -WindowStyle Hidden -Wait -PassThru
    if($check.ExitCode -ne 0){throw 'Paquet USB incomplet'}
    New-SkinPreview
    New-SourceBundle
    & $Compiler -q installer/Setup.iss
    if($LASTEXITCODE){throw 'Compilation Inno Setup'}
    Get-FileHash releases/MicFilter-1.8.0-direct/MicFilter-Setup.exe
} finally {
    try { if($cleanStage){Remove-GeneratedTree $stage} } finally { Pop-Location }
}
