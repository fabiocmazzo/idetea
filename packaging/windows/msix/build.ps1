param([Parameter(Mandatory)][string]$Source)
$ErrorActionPreference = 'Stop'
python "$PSScriptRoot/build.py" $Source
if ($LASTEXITCODE -ne 0) { throw "MSIX build failed ($LASTEXITCODE)" }
