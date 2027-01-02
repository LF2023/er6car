# SPDX-License-Identifier: MIT
[CmdletBinding()]
param(
    [string]$Root = '',
    [string]$OutFile
)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Root)) {
    $Root = Split-Path -Parent $PSScriptRoot
}

function Get-BuildDirectories([IO.DirectoryInfo]$base) {
    foreach ($project in $base.GetDirectories()) {
        $direct = $project.Name -eq 'p2.8-candidate' -or $project.Name -like 'er6-*'
        if (!$direct -and $project.Name -notin 'usb-wired-prep','carplay-livi-prep') { continue }
        if ($project.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
        $parents = if ($direct) { $project } else { $project.GetDirectories() }
        foreach ($parent in $parents) {
            if ($parent.Name -in '.git','target') { continue }
            if ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
            foreach ($build in $parent.GetDirectories('build')) {
                if ($build.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
                $build
            }
        }
    }
}

function Get-ArmEntry([string]$name,[string]$path) {
    $stream = [IO.File]::OpenRead($path)
    try {
        $header = New-Object byte[] 20
        if ($stream.Read($header,0,20) -ne 20 -or
            [BitConverter]::ToString($header,0,7) -ne '7F-45-4C-46-01-01-01' -or
            $header[18] -ne 40 -or $header[19] -ne 0) { return }
        $stream.Position = 0
        $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash.ToLowerInvariant()
        [ordered]@{path=$name; bytes=$stream.Length; sha256=$hash}
    } finally { $stream.Dispose() }
}

try {
    $base = Get-Item -LiteralPath $Root -Force
    if ($base.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
    $prefix = $base.FullName.TrimEnd('\') + '\'
    $files = [Collections.Generic.SortedDictionary[string,string]]::new([StringComparer]::Ordinal)
    foreach ($build in (Get-BuildDirectories $base)) {
        foreach ($file in $build.GetFiles()) {
            if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
            $files.Add($file.FullName.Substring($prefix.Length).Replace('\','/'),$file.FullName)
        }
    }
    $entries = New-Object System.Collections.ArrayList
    $rejected = New-Object System.Collections.ArrayList
    foreach ($name in $files.Keys) {
        $entry = Get-ArmEntry $name $files[$name]
        if ($null -eq $entry) { [void]$rejected.Add($name) }
        else { [void]$entries.Add($entry) }
    }
    $json = [ordered]@{files=$entries; rejected=$rejected} | ConvertTo-Json -Depth 5 -Compress
    if ($rejected.Count -or !$entries.Count) { $json; exit 1 }
    if ($PSBoundParameters.ContainsKey('OutFile')) {
        $destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)
        $data = [Text.Encoding]::UTF8.GetBytes($json)
        $output = [IO.File]::Open($destination,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write)
        try { $output.Write($data,0,$data.Length) } finally { $output.Dispose() }
    } else { $json }
} catch {
    [Console]::Error.WriteLine('Manifest failed: check paths, links, read access and output collision.')
    exit 2
}
exit 0
