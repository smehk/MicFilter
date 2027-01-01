#requires -Version 7.0
# Mise à niveau silencieuse d'une version publiée vers une autre. Pour une machine jetable
# (GitHub Actions) : installe MicFilter et son pilote.
param([string]$From='1.8.0', [string]$To='2.0.0', [switch]$Auto)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true'){ throw 'Réservé à une machine de test jetable.' }
$key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RNNoise4_is1'
$work=(New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\upgrade").FullName
function Install([string]$version, [string[]]$extra) {
    $setup="$work\$version\MicFilter-Setup.exe"
    [void](New-Item -ItemType Directory -Force "$work\$version")
    Invoke-WebRequest "https://github.com/smehk/MicFilter/releases/download/v$version/MicFilter-Setup.exe" -OutFile $setup
    $arguments=@('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-','/LANG=en',"/LOG=$work\$version.log")+$extra
    $process=Start-Process $setup -ArgumentList $arguments -PassThru
    if(!$process.WaitForExit(600000)){ throw "Installation $version bloquée" }
    Get-Content "$work\$version.log" -Tail 40
    if($process.ExitCode -ne 0){ throw "Installation $version : code $($process.ExitCode)" }
    $entry=Get-ItemProperty $key
    if($entry.DisplayVersion -ne $version){ throw "Version installée : $($entry.DisplayVersion)" }
    $entry.InstallLocation
}
$folder=(Install $From @())[-1]
"$From : $((Get-ChildItem $folder -File).Count) fichiers"
Get-Process MicFilter -ErrorAction SilentlyContinue | Stop-Process
if($Auto){
    # La version installée doit trouver, télécharger et installer la suivante sans aide.
    Start-Process (Join-Path $folder 'MicFilter.exe') -WorkingDirectory $folder
    $limit=(Get-Date).AddMinutes(6)
    while((Get-ItemProperty $key).DisplayVersion -ne $To){
        if((Get-Date) -gt $limit){ throw "La $From ne s'est pas mise à jour toute seule" }
        Start-Sleep -Seconds 5
    }
    Start-Sleep -Seconds 30
    $app=Get-Process MicFilter -ErrorAction SilentlyContinue
    "Mise à jour automatique $From vers $To réussie ; relancée : $([bool]$app) ; fichiers : $((Get-ChildItem $folder -File).Count)"
    $app | Stop-Process
    return
}
# Les mêmes options que la mise à jour automatique.
$folder=(Install $To @('/MFINLINE=1','/NOCLOSEAPPLICATIONS','/NORESTARTAPPLICATIONS','/MFRESTART=tray'))[-1]
$left=@(Get-ChildItem $folder -File | Where-Object Name -notmatch '^(MicFilter\.exe|rnnoise_mono\.dll|unins.*)$')
if($left){ throw "Fichiers de l'ancienne version restants : $($left.Name -join ', ')" }
$exe=Join-Path $folder 'MicFilter.exe'
if((Get-Item $exe).VersionInfo.ProductVersion -ne $To){ throw 'Exécutable inattendu' }
$test=Start-Process $exe -ArgumentList 'test' -WorkingDirectory $work -PassThru
if(!$test.WaitForExit(60000) -or $test.ExitCode -ne 0){ Get-Content "$work\test.log"; throw 'Auto-test en échec' }
Get-Content "$work\test.log"
Start-Sleep -Seconds 5
$app=Get-Process MicFilter -ErrorAction SilentlyContinue
if($app){ "Application relancée : oui"; $app | Stop-Process } else { "Application relancée : non" }
"Mise à niveau $From vers $To réussie"
