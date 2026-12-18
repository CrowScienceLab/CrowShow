$ErrorActionPreference = 'Stop'
if (-not [Type]::GetTypeFromProgID('HShow.Application')) { exit 2 }

$wasRunning = [bool](Get-Process -Name HShow -ErrorAction SilentlyContinue)
$office = $null
$presentation = $null
try {
    $office = New-Object -ComObject HShow.Application
    # Open the temporary input copy read-only without a document window.
    $presentation = $office.Presentations.Open($env:CROWSHOW_PPT_SOURCE, -1, 0, 0)
    $presentation.SaveAs($env:CROWSHOW_PPT_OUTPUT, $office.ppSaveAsPDF, 0)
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
