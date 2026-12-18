$ErrorActionPreference = 'Stop'
if (-not [Type]::GetTypeFromProgID('PowerPoint.Application')) { exit 2 }

$wasRunning = [bool](Get-Process -Name POWERPNT -ErrorAction SilentlyContinue)
$office = $null
$presentation = $null
try {
    $office = New-Object -ComObject PowerPoint.Application
    $previousSecurity = $office.AutomationSecurity
    try {
        $office.AutomationSecurity = 3 # msoAutomationSecurityForceDisable
        # Read-only, open a separate untitled copy, without a visible document window.
        $presentation = $office.Presentations.Open($env:CROWSHOW_PPT_SOURCE, -1, -1, 0)
    } finally {
        $office.AutomationSecurity = $previousSecurity
    }
    $slideCount = $presentation.Slides.Count
    if ($slideCount -lt 1) { throw 'No slides to export.' }
    $range = $presentation.PrintOptions.Ranges.Add(1, $slideCount)
    # Export slide pages to PDF and preserve Office information rights and labels.
    $presentation.ExportAsFixedFormat($env:CROWSHOW_PPT_OUTPUT, 2, 1, 0, 1, 1, 0, $range, 1, '', $false, $true, $true, $true, $false)
} catch {
    exit 1
} finally {
    if ($null -ne $presentation) {
        try { $presentation.Close() } catch {}
    }
    if ($null -ne $office -and -not $wasRunning) {
        try { if ($office.Presentations.Count -eq 0) { $office.Quit() } } catch {}
    }
}
