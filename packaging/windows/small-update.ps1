# Make a small update: the files that changed between two installer runs, each as a patch.
# Windows' own delta tool (msdelta) and zstd both try; the smaller patch is kept.
param([Parameter(Mandatory)][string]$App, [Parameter(Mandatory)][string]$NewRun)
$ErrorActionPreference = 'Stop'
if ($NewRun -notmatch '^\d+$') { throw 'NewRun must be a run number' }
$baseRun = (Get-Content "$PSScriptRoot/update-base.txt" -Raw).Trim()
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class MsDelta {
  [StructLayout(LayoutKind.Sequential)] public struct Input { public IntPtr Start; public UIntPtr Size; [MarshalAs(UnmanagedType.Bool)] public bool Editable; }
  [DllImport("msdelta.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool CreateDeltaW(long types, long set, long reset, string source, string target, string sourceOptions, string targetOptions, Input options, IntPtr time, uint hash, string delta);
  [DllImport("msdelta.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool ApplyDeltaW(long flags, string source, string delta, string target);
}
"@
$work = New-Item -ItemType Directory -Force (Join-Path $PWD 'dist/small-update-work')
$out = New-Item -ItemType Directory -Force (Join-Path $PWD 'dist/small-update')
function Get-Build($run, $name) {
    $dir = Join-Path $work $name
    gh run download $run -n "$App-windows-x64" -D $dir
    if ($LASTEXITCODE) { throw "could not download run $run" }
    $zip = Get-ChildItem $dir -Recurse -Filter *portable*.zip | Select-Object -First 1
    Expand-Archive $zip.FullName "$dir-files"
    (Get-ChildItem "$dir-files" -Directory | Select-Object -First 1).FullName
}
$old = Get-Build $baseRun 'old'
$new = Get-Build $NewRun 'new'
$files = @()
$n = 0
foreach ($f in Get-ChildItem $new -Recurse -File) {
    $path = [IO.Path]::GetRelativePath($new, $f.FullName)
    $from = Join-Path $old $path
    $sha = (Get-FileHash $f.FullName).Hash
    $was = if (Test-Path -LiteralPath $from) { (Get-FileHash -LiteralPath $from).Hash } else { $null }
    if ($sha -eq $was) { continue }
    $n++
    $best = @{ how = 'copy'; file = $f.FullName; size = $f.Length }
    if ($was) {
        $md = Join-Path $work "$n.msdelta"
        # 0x8F: raw files and 32/64-bit programs. 0x20000: no size limit.
        if ([MsDelta]::CreateDeltaW(0x8F, 0x20000, 0, $from, $f.FullName, $null, $null, [MsDelta+Input]::new(), [IntPtr]::Zero, 0x800c, $md)) {
            $check = "$md.check"
            $same = [MsDelta]::ApplyDeltaW(0, $from, $md, $check) -and (Get-FileHash $check).Hash -eq $sha
            "$path msdelta $((Get-Item $md).Length) correct=$same"
            if ($same -and (Get-Item $md).Length -lt $best.size) { $best = @{ how = 'msdelta'; file = $md; size = (Get-Item $md).Length } }
        } else { "$path msdelta failed: $([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
        $zs = Join-Path $work "$n.zstd"
        zstd -q -f -19 --long=30 "--patch-from=$from" $f.FullName -o $zs
        if ($LASTEXITCODE -eq 0) {
            "$path zstd $((Get-Item $zs).Length)"
            if ((Get-Item $zs).Length -lt $best.size) { $best = @{ how = 'zstd'; file = $zs; size = (Get-Item $zs).Length } }
        } else { "$path zstd failed" }
    }
    Copy-Item -LiteralPath $best.file (Join-Path $out "$n.bin")
    $files += [ordered]@{ path = $path; how = $best.how; data = "$n.bin"; old = $was; new = $sha }
}
$gone = @(Get-ChildItem $old -Recurse -File | ForEach-Object { [IO.Path]::GetRelativePath($old, $_.FullName) } | Where-Object { -not (Test-Path -LiteralPath (Join-Path $new $_)) })
[ordered]@{ app = $App; base = $baseRun; run = $NewRun; files = $files; removed = $gone } | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $out 'update.json')
"update size: $([math]::Round((Get-ChildItem $out | Measure-Object Length -Sum).Sum / 1MB, 1)) MB, $($files.Count) files"
