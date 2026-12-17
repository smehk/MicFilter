$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$code = Get-Content "$PSScriptRoot/../src/Pixel.cs" -Raw
Add-Type -ReferencedAssemblies System.Collections,System.Drawing.Common,System.Drawing.Primitives,System.Private.Windows.Core,System.Private.Windows.GdiPlus -TypeDefinition ($code.Replace('partial class Host','public class MicIconSource').Replace('static class Pixel','public static class Pixel'))
$images = foreach ($n in 16,20,24,32,40,48,64,128,256) {
    $bitmap=[Drawing.Bitmap]::new($n,$n)
    $g=[Drawing.Graphics]::FromImage($bitmap)
    $w=2*[Math]::Round($n*.4)
    [MicIconSource+Pixel]::Logo($g,[Drawing.Rectangle]::new(($n-$w)/2,0,$w,$n),0,0)
    $stream=[IO.MemoryStream]::new()
    $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
    [pscustomobject]@{Size=$n;Data=$stream.ToArray()}
    $stream.Dispose();$g.Dispose();$bitmap.Dispose()
}
$writer=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot/../assets/MicFilter.ico"))
try {
    $writer.Write([int16]0);$writer.Write([int16]1);$writer.Write([int16]$images.Count)
    $pos=6+16*$images.Count
    foreach($img in $images){
        $writer.Write([byte]($img.Size%256));$writer.Write([byte]($img.Size%256))
        $writer.Write([int16]0);$writer.Write([int16]1);$writer.Write([int16]32)
        $writer.Write([int]$img.Data.Length);$writer.Write([int]$pos)
        $pos+=$img.Data.Length
    }
    foreach($img in $images){$writer.Write([byte[]]$img.Data)}
} finally {$writer.Dispose()}
