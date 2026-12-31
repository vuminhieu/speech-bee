# Goes through the pages of an NSIS installer like a user who only presses Next, and prints every page as one line of JSON.
# It works on a desktop of its own: nothing shows on the screen, and only windows of that desktop are touched.
param(
  [Parameter(Mandatory)][string]$Exe,
  [string]$Arguments = "",
  # Text of a choice to pick where a page has it, or "#2" for the second one. Empty: keep what is selected.
  [string]$Choose = "",
  # Typed into the page for the folder.
  [string]$Folder = "",
  # Part of the text of a page at which to press Cancel.
  [string]$CancelAt = "",
  # Takes the ticks off the last page: start the app, shortcut on the desktop.
  [switch]$Untick,
  # Answer to message boxes: 1 OK, 2 Cancel, 4 Retry.
  [int]$Answer = 1,
  [int]$Seconds = 60
)
Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public static class Driver {
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct Startup { public int cb; public string r, desktop, title; public int x,y,w,h,cx,cy,fill,flags; public short show, r2; public IntPtr r3,i,o,e; }
  [StructLayout(LayoutKind.Sequential)] struct Proc { public IntPtr process, thread; public int pid, tid; }
  [DllImport("user32", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateDesktopW(string n, IntPtr d, IntPtr m, int f, uint a, IntPtr s);
  [DllImport("user32", SetLastError=true)] static extern bool SetThreadDesktop(IntPtr d);
  [DllImport("user32")] static extern bool EnumDesktopWindows(IntPtr d, EnumProc p, IntPtr l);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr h, EnumProc p, IntPtr l);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, StringBuilder l, uint f, uint t, out IntPtr r);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, string l, uint f, uint t, out IntPtr r);
  [DllImport("user32")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32")] static extern int GetWindowLongW(IntPtr h, int i);
  [DllImport("kernel32", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool CreateProcessW(string a, StringBuilder c, IntPtr p, IntPtr t, bool i, uint f, IntPtr e, string d, ref Startup s, out Proc o);
  [DllImport("kernel32")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32")] static extern bool GetExitCodeProcess(IntPtr h, out int c);
  [DllImport("kernel32")] static extern bool TerminateProcess(IntPtr h, uint c);

  static string Class(IntPtr h) { var s = new StringBuilder(64); GetClassNameW(h, s, 64); return s.ToString(); }
  static string Text(IntPtr h) { var s = new StringBuilder(2048); IntPtr r; SendMessageTimeoutW(h, 0xD, (IntPtr)2048, s, 2, 2000, out r); return s.ToString().Replace("\r", "").Replace("\n", " ").Trim(); }
  static long Ask(IntPtr h, uint m) { IntPtr r; SendMessageTimeoutW(h, m, IntPtr.Zero, (string)null, 2, 2000, out r); return r.ToInt64(); }
  static string Json(string s) { return "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\t", " ") + "\""; }

  static IntPtr desktop;
  static List<IntPtr> Dialogs() { var l = new List<IntPtr>(); EnumDesktopWindows(desktop, (h, p) => { if (IsWindowVisible(h) && Class(h) == "#32770") l.Add(h); return true; }, IntPtr.Zero); return l; }
  static List<IntPtr> Controls(IntPtr w) { var l = new List<IntPtr>(); EnumChildWindows(w, (h, p) => { if (IsWindowVisible(h)) l.Add(h); return true; }, IntPtr.Zero); return l; }

  public static void Run(string exe, string args, string choose, string folder, string cancelAt, bool untick, int answer, int seconds) {
    Exception failed = null;
    // A thread without windows, because only such a thread can move to another desktop.
    var t = new Thread(() => { try { Walk(exe, args, choose, folder, cancelAt, untick, answer, seconds, Console.Out.WriteLine); } catch (Exception e) { failed = e; } });
    t.Start(); t.Join();
    if (failed != null) throw failed;
  }

  static void Walk(string exe, string args, string choose, string folder, string cancelAt, bool untick, int answer, int seconds, Action<string> print) {
    string name = "sbkit" + Guid.NewGuid().ToString("N").Substring(0, 8);
    desktop = CreateDesktopW(name, IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero);
    if (desktop == IntPtr.Zero || !SetThreadDesktop(desktop)) throw new Exception("no desktop: " + Marshal.GetLastWin32Error());
    var s = new Startup(); s.cb = Marshal.SizeOf(s); s.desktop = name; Proc p;
    if (!CreateProcessW(null, new StringBuilder("\"" + exe + "\" " + args), IntPtr.Zero, IntPtr.Zero, false, 0, IntPtr.Zero, null, ref s, out p)) throw new Exception("not started: " + Marshal.GetLastWin32Error());
    var end = DateTime.UtcNow.AddSeconds(seconds); string last = "";
    while (WaitForSingleObject(p.process, 100) != 0) {
      if (DateTime.UtcNow > end) { TerminateProcess(p.process, 99); print("{\"timeout\":true}"); break; }
      foreach (var w in Dialogs()) {
        IntPtr next = GetDlgItem(w, 1), cancel = GetDlgItem(w, 2); var controls = Controls(w);
        // Only the wizard has the branding text, which has this number.
        if (GetDlgItem(w, 1028) == IntPtr.Zero) {
          var box = new List<string>(); var buttons = new List<string>();
          foreach (var c in controls) if (Class(c) == "Static") box.Add(Text(c)); else if (Class(c) == "Button") buttons.Add(Json(Text(c)));
          print("{\"box\":" + Json(string.Join(" ", box.ToArray()).Trim()) + ",\"buttons\":[" + string.Join(",", buttons.ToArray()) + "],\"answer\":" + answer + "}");
          PostMessageW(w, 0x111, (IntPtr)answer, GetDlgItem(w, answer)); Thread.Sleep(300); continue;
        }
        // Only an installation that was given up leaves nothing but Cancel.
        if (next != IntPtr.Zero && !IsWindowEnabled(next) && cancel != IntPtr.Zero && IsWindowEnabled(cancel) && IsWindowVisible(cancel)) {
          if (seen != "stopped") { seen = "stopped"; continue; }
          var left = new List<string>(); foreach (var c in controls) if (Class(c) == "Static" && Text(c) != "") left.Add(Text(c));
          print("{\"stopped\":" + Json(string.Join(" | ", left.ToArray())) + "}");
          PostMessageW(w, 0x111, (IntPtr)2, cancel); Thread.Sleep(300); continue;
        }
        if (next == IntPtr.Zero || !IsWindowEnabled(next) || !IsWindowVisible(next)) continue;
        var texts = new List<string>(); var marks = new List<string>(); IntPtr pick = IntPtr.Zero, edit = IntPtr.Zero, ticked = IntPtr.Zero;
        foreach (var c in controls) {
          string kind = Class(c), text = Text(c); int style = GetWindowLongW(c, -16) & 0xF;
          if (kind == "Button" && (style == 2 || style == 3 || style == 4 || style == 9)) { marks.Add((Ask(c, 0xF0) == 1 ? "[x] " : "[ ] ") + text); if (untick && (style == 2 || style == 3) && Ask(c, 0xF0) == 1) ticked = c; if (choose != "" && (text == choose || choose == "#" + marks.Count)) pick = c; }
          else if (kind == "Edit") { texts.Add("folder=" + text); edit = c; }
          else if (kind == "Static" && text != "") texts.Add(text);
        }
        string page = Json(string.Join(" | ", texts.ToArray())), state = page + string.Join("", marks.ToArray()) + Text(next) + w;
        if (state == last) continue;
        // The page may still be building. Look again and act when nothing moved.
        if (state != seen) { seen = state; continue; }
        if (ticked != IntPtr.Zero) { Ask(ticked, 0xF5); continue; }
        if (pick != IntPtr.Zero && Ask(pick, 0xF0) != 1) { Ask(pick, 0xF5); continue; }
        if (edit != IntPtr.Zero && folder != "" && Text(edit) != folder) { IntPtr r; SendMessageTimeoutW(edit, 0xC, IntPtr.Zero, folder, 2, 2000, out r); continue; }
        last = state;
        var m = new List<string>(); foreach (var x in marks) m.Add(Json(x));
        bool stop = cancelAt != "" && page.Contains(cancelAt);
        print("{\"page\":" + page + ",\"choices\":[" + string.Join(",", m.ToArray()) + "],\"press\":" + Json(Text(stop ? cancel : next)) + "}");
        PostMessageW(w, 0x111, (IntPtr)(stop ? 2 : 1), stop ? cancel : next);
      }
    }
    int code; GetExitCodeProcess(p.process, out code);
    print("{\"exit\":" + code + "}");
  }
  static string seen = "";
}
'@
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
[Driver]::Run($Exe, $Arguments, $Choose, $Folder, $CancelAt, [bool]$Untick, $Answer, $Seconds)
