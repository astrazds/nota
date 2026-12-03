# Captures and drives one Nota window on Windows. Run it with Windows PowerShell:
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .claude\skills\verify\nota-window.ps1 <action> ...
# Every action targets one process ID. Input is posted to that window only, so
# it does not need focus and cannot reach another application.
param(
    [Parameter(Mandatory, Position = 0)]
    [ValidateSet('start', 'shot', 'click', 'type', 'close')]
    [string]$Action,
    [string]$Exe = 'target\debug\nota.exe',
    [string]$DataDir,
    [int]$ProcessId,
    [string]$Out,
    [int]$X,
    [int]$Y,
    [string]$Text
)

$ErrorActionPreference = 'Stop'

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;

public static class NotaWindow {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool ScreenToClient(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);

    public static string Shot(IntPtr h, string path) {
        RECT r; GetWindowRect(h, out r);
        int width = r.R - r.L, height = r.B - r.T;
        using (var bitmap = new Bitmap(width, height)) {
            using (var graphics = Graphics.FromImage(bitmap)) {
                IntPtr dc = graphics.GetHdc();
                PrintWindow(h, dc, 2);
                graphics.ReleaseHdc(dc);
            }
            bitmap.Save(path);
        }
        return width + "x" + height;
    }

    // x and y are pixels in a capture made by Shot.
    public static string Click(IntPtr h, int x, int y) {
        RECT r; GetWindowRect(h, out r);
        var p = new POINT { X = r.L + x, Y = r.T + y };
        ScreenToClient(h, ref p);
        IntPtr at = (IntPtr)((p.Y << 16) | (p.X & 0xFFFF));
        PostMessage(h, 0x0200, IntPtr.Zero, at);
        PostMessage(h, 0x0201, (IntPtr)1, at);
        PostMessage(h, 0x0202, IntPtr.Zero, at);
        return p.X + "," + p.Y;
    }

    public static void Type(IntPtr h, string text) {
        foreach (char c in text) PostMessage(h, 0x0102, (IntPtr)c, (IntPtr)1);
    }
}
'@
$null = [NotaWindow]::SetProcessDPIAware()

function Assert-NotaProcess($process) {
    # A stale or mistyped ID must not reach another application.
    if ($process.ProcessName -ne 'nota') { throw "Process $ProcessId is '$($process.ProcessName)', not nota." }
    $process
}

function Get-NotaProcess { Assert-NotaProcess (Get-Process -Id $ProcessId) }

function Get-NotaWindow {
    $process = Get-NotaProcess
    if ($process.MainWindowHandle -eq [IntPtr]::Zero) { throw "Process $ProcessId has no window." }
    $process
}

switch ($Action) {
    'start' {
        if (-not $DataDir) {
            $DataDir = Join-Path ([IO.Path]::GetTempPath()) ('nota-verify-' + [guid]::NewGuid())
            New-Item -ItemType Directory $DataDir | Out-Null
        }
        # Windows PowerShell joins the arguments with spaces and does not quote them.
        # A backslash before the closing quote would escape it, so double a trailing run.
        $quoted = '"' + ($DataDir -replace '\\+$', '$0$0') + '"'
        $process = Start-Process (Resolve-Path $Exe) -ArgumentList '--data-dir', $quoted -PassThru
        for ($i = 0; $i -lt 40 -and -not $process.HasExited; $i++) {
            Start-Sleep -Milliseconds 250
            $process.Refresh()
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) { break }
        }
        "pid=$($process.Id) exited=$($process.HasExited) profile=$DataDir"
    }
    'shot' {
        "window " + [NotaWindow]::Shot((Get-NotaWindow).MainWindowHandle, $Out) + " saved to $Out"
    }
    'click' {
        "clicked client " + [NotaWindow]::Click((Get-NotaWindow).MainWindowHandle, $X, $Y)
    }
    'type' {
        [NotaWindow]::Type((Get-NotaWindow).MainWindowHandle, $Text)
        "typed $($Text.Length) characters"
    }
    'close' {
        # No process proves nothing: the ID may be mistyped. Do not report an exit nobody saw.
        $process = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
        if (-not $process) { "not-running pid=$ProcessId"; return }
        $process = Assert-NotaProcess $process
        # Windows reports an exit code only through a handle opened before the exit.
        # Call the getter as a method: PowerShell swallows an exception from a property read.
        try { $null = $process.get_Handle() } catch [InvalidOperationException] { 'exited=True code=unknown'; return }
        $null = $process.CloseMainWindow()
        if ($process.WaitForExit(8000)) { "exited=True code=$($process.ExitCode)" } else { 'exited=False' }
    }
}
