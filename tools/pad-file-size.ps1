# Sets File_Size_Bytes/K/MB in website/pad.xml to the size of the installer of
# the version the file names, read from that GitHub release:
#
#   tools\pad-file-size.ps1
#
# The installer doesn't exist when release-please.yml writes the version into
# pad.xml, so deploy-website.yml runs this on the copy it publishes, and
# release.yml starts that deploy once the installer is uploaded. See "PAD File"
# in docs/release.md.
#
# No release or installer yet (the release is still being built, or its build
# failed): a warning, and the file stays as it was. Anything else that goes
# wrong (GitHub can't be asked, a size field is missing) is an error, and
# nothing is written.
param(
    [string]$Path = (Join-Path $PSScriptRoot '../website/pad.xml'),
    [string]$Repo = 'dvalfrid/rigstats'
)

$ErrorActionPreference = 'Stop'

$Path = (Resolve-Path $Path).Path
$text = [IO.File]::ReadAllText($Path)
$xml = [xml]$text
$version = $xml.SelectSingleNode('//Program_Version').InnerText
$url = $xml.SelectSingleNode('//Primary_Download_URL').InnerText
if (-not $version -or -not $url) { throw "$Path has no Program_Version or Primary_Download_URL." }
$name = ($url -split '/')[-1]

$answer = (gh release view "v$version" --repo $Repo --json assets 2>&1) -join "`n"
if ($LASTEXITCODE -ne 0) {
    if ($answer -notmatch 'release not found') { throw "Could not read release v${version}: $answer" }
    Write-Host "::warning::No release v$version yet; the file sizes in pad.xml are left as they were."
    exit 0
}

$asset = ($answer | ConvertFrom-Json).assets |
    Where-Object { $_.name -eq $name -and $_.state -eq 'uploaded' -and $_.size -gt 0 }
if (-not $asset) {
    Write-Host "::warning::Release v$version has no $name yet; the file sizes in pad.xml are left as they were."
    exit 0
}

$bytes = [long]$asset.size
$sizes = [ordered]@{
    File_Size_Bytes = $bytes
    File_Size_K     = [long][math]::Round($bytes / 1KB, [MidpointRounding]::AwayFromZero)
    File_Size_MB    = [long][math]::Round($bytes / 1MB, [MidpointRounding]::AwayFromZero)
}
foreach ($tag in $sizes.Keys) {
    $element = "<$tag>[^<]*</$tag>"
    $count = [regex]::Matches($text, $element).Count
    if ($count -ne 1) { throw "$Path should have one <$tag> element, found $count." }
    $text = [regex]::Replace($text, $element, "<$tag>$($sizes[$tag])</$tag>")
}
[IO.File]::WriteAllText($Path, $text)
Write-Host "pad.xml: $name is $bytes bytes ($($sizes.File_Size_K) K, $($sizes.File_Size_MB) MB)"
