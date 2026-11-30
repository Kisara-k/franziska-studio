# Lists the top-level windows of the running development build with their size and whether
# Windows reports them visible. A check for surfaces whose page cannot tell (a hidden WebView
# still reports itself visible).
#   powershell -File scripts/visible-windows.ps1 [-ProcessName franziska-studio]
param([string]$ProcessName = "franziska-studio")

Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class Win {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr hwnd, int index);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    public static List<string> List(uint pid) {
        var rows = new List<string>();
        EnumWindows((h, l) => {
            uint owner; GetWindowThreadProcessId(h, out owner);
            if (owner == pid) {
                RECT r; GetWindowRect(h, out r);
                int w = r.R - r.L, hgt = r.B - r.T;
                bool through = (GetWindowLong(h, -20) & 0x20) != 0;
                if (w > 50 && hgt > 50) rows.Add(w + "x" + hgt + " at=" + r.L + "," + r.T + " visible=" + IsWindowVisible(h) + " clickthrough=" + through);
            }
            return true;
        }, IntPtr.Zero);
        return rows;
    }
}
"@

foreach ($p in Get-Process -Name $ProcessName -ErrorAction SilentlyContinue) {
    [Win]::List([uint32]$p.Id)
}
