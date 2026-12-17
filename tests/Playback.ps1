param([string]$Folder='builds/publish')
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
foreach($lib in 'NAudio.Core','NAudio.Wasapi','MicFilter'){$asm=[Reflection.Assembly]::LoadFrom("$((Resolve-Path $Folder).Path)/$lib.dll")}
$flags=[Reflection.BindingFlags]'Instance,NonPublic,Public'
$view=$asm.GetType('Host+VoiceTest')
$test=[Activator]::CreateInstance($view,@($false))
$clip=[Activator]::CreateInstance($asm.GetType('Host+Audition+Clip'))
try {
    # Zero-filled arrays only. Never start capture or read user audio.
    $clip.Ready=$true
    $view.GetField('clip',$flags).SetValue($test,$clip)
    $view.GetField('ready',$flags).SetValue($test,$true)
    $view.GetField('deadline',$flags).SetValue($test,([Environment]::TickCount64+60000))
    foreach($name in 'before','after'){
        $button=$view.GetField($name,$flags).GetValue($test)
        $watch=[Diagnostics.Stopwatch]::StartNew()
        $view.GetMethod('Play',$flags).Invoke($test,@($button))
        $out=$view.GetField('output',$flags).GetValue($test)
        "$name $($out.FriendlyName)"
        while($view.GetField('player',$flags).GetValue($test) -and $watch.ElapsedMilliseconds -lt 8500){
            [System.Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 15
        }
        $err=$view.GetField('error',$flags).GetValue($test)
        if($err -or $watch.ElapsedMilliseconds -lt 4500 -or $watch.ElapsedMilliseconds -ge 8500){throw "Playback $name failed ($err) after $($watch.ElapsedMilliseconds) ms"}
        "$name OK $($watch.ElapsedMilliseconds) ms"
    }
} finally {$test.Dispose();$clip.Dispose()}
