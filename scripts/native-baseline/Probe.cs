// What times the window from outside: real clicks, the pixels on the screen, the files on the disk, the processes.
// Nothing in the app is asked, so the release build runs as it ships. C# 5, as Windows PowerShell compiles it.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public class Frame { public double At; public float[] Cells; public float[] Hues; public bool[] Ink; }

public class Drawn {
  public double First;    // ms to the first frame that differs from the one before the click
  public double Done;     // ms to the first frame from which 95 % of the change stays on the screen, or 75 % if it never stops
  public double Legible;  // ms to the first frame from which all there is to read stays, though a background may still fade
  public double Step;     // median ms between frames: the resolution of the two above
  public int Frames;
  public bool Still;      // false when it was still moving at the end, as the turning graph is
  public double[] Curve;  // ms and share of the change left, frame by frame, so another rule can be tried on the same run
}

public static class Probe {
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
  [StructLayout(LayoutKind.Sequential)] struct Mouse { public int X, Y; public uint Data, Flags, Time; public IntPtr Extra; }
  [StructLayout(LayoutKind.Sequential)] struct Key { public ushort Code, Scan; public uint Flags, Time; public IntPtr Extra; }
  [StructLayout(LayoutKind.Explicit)] struct Either { [FieldOffset(0)] public Mouse Mouse; [FieldOffset(0)] public Key Key; }
  [StructLayout(LayoutKind.Sequential)] struct Input { public uint Type; public Either What; }
  [StructLayout(LayoutKind.Sequential)] struct Header {
    public uint Size; public int Width, Height; public ushort Planes, Bits; public uint Compression, Bytes;
    public int PerX, PerY; public uint Used, Important;
  }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Auto)] struct Entry {
    public uint Size, Usage, Id; public IntPtr Heap; public uint Module, Threads, Parent; public int Priority; public uint Flags;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string File;
  }
  delegate bool Seen(IntPtr window, IntPtr extra);

  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] static extern uint SendInput(uint count, Input[] inputs, int size);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr window);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr window, IntPtr dc);
  [DllImport("user32.dll")] static extern bool EnumWindows(Seen seen, IntPtr extra);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr one);
  [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc, IntPtr one);
  [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr dc, ref Header header, uint usage, out IntPtr bits, IntPtr section, uint offset);
  [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr to, int x, int y, int w, int h, IntPtr from, int fx, int fy, uint how);
  [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint ms);
  [DllImport("kernel32.dll")] static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint process);
  [DllImport("kernel32.dll", CharSet = CharSet.Auto)] static extern bool Process32First(IntPtr snapshot, ref Entry entry);
  [DllImport("kernel32.dll", CharSet = CharSet.Auto)] static extern bool Process32Next(IntPtr snapshot, ref Entry entry);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);

  const int Columns = 48, Rows = 32, Hue = 24, Every = 3;
  static readonly Stopwatch Clock = Stopwatch.StartNew();
  // Without it a sleep of 1 ms takes up to 16, and so would every look at the disk.
  static readonly uint Fine = timeBeginPeriod(1);
  public static double Now() { return Clock.Elapsed.TotalMilliseconds; }

  // ---- the screen

  sealed class Eye : IDisposable {
    readonly IntPtr screen, memory, picture, was, bits;
    readonly int x, y, w, h;
    readonly byte[] bytes;
    public Eye(int x, int y, int w, int h) {
      this.x = x; this.y = y; this.w = w; this.h = h;
      screen = GetDC(IntPtr.Zero);
      memory = CreateCompatibleDC(screen);
      Header header = new Header();
      header.Size = (uint)Marshal.SizeOf(typeof(Header));
      header.Width = w; header.Height = -h; header.Planes = 1; header.Bits = 32;
      picture = CreateDIBSection(memory, ref header, 0, out bits, IntPtr.Zero, 0);
      was = SelectObject(memory, picture);
      bytes = new byte[w * h * 4];
    }
    public Frame Look() {
      BitBlt(memory, 0, 0, w, h, screen, x, y, 0x00CC0020);
      double at = Now();
      Marshal.Copy(bits, bytes, 0, bytes.Length);
      float[] cells = new float[Columns * Rows * 3], hues = new float[Hue * 3];
      int[] many = new int[Columns * Rows];
      int all = 0;
      for (int py = 0; py < h; py += Every) {
        int row = py * Rows / h * Columns, line = py * w * 4;
        for (int px = 0; px < w; px += Every) {
          int cell = row + px * Columns / w, pixel = line + px * 4;
          many[cell]++; all++;
          for (int c = 0; c < 3; c++) {
            byte value = bytes[pixel + c];
            cells[cell * 3 + c] += value;
            hues[c * Hue + value * Hue / 256]++;
          }
        }
      }
      for (int i = 0; i < cells.Length; i++) cells[i] /= Math.Max(1, many[i / 3]);
      for (int i = 0; i < hues.Length; i++) hues[i] /= Math.Max(1, all);
      return new Frame { At = at, Cells = cells, Hues = hues, Ink = Inked(bytes, w, h) };
    }
    // Every pixel as it is, for a strip small enough to be read whole.
    public byte[] Whole() {
      BitBlt(memory, 0, 0, w, h, screen, x, y, 0x00CC0020);
      Marshal.Copy(bits, bytes, 0, bytes.Length);
      return (byte[])bytes.Clone();
    }
    public void Dispose() {
      SelectObject(memory, was); DeleteObject(picture); DeleteDC(memory); ReleaseDC(IntPtr.Zero, screen);
    }
  }

  // Where something is written or drawn: what stands well out of the tone most of the picture has. A pale background does not.
  public static bool[] Inked(byte[] bytes, int w, int h) {
    int across = (w + Every - 1) / Every, down = (h + Every - 1) / Every;
    int[] tones = new int[across * down], many = new int[256];
    for (int y = 0; y < down; y++) for (int x = 0; x < across; x++) {
      int pixel = (y * Every * w + x * Every) * 4;
      int tone = (bytes[pixel] + bytes[pixel + 1] * 2 + bytes[pixel + 2]) / 4;
      tones[y * across + x] = tone; many[tone]++;
    }
    int ground = 0;
    for (int i = 1; i < 256; i++) if (many[i] > many[ground]) ground = i;
    bool[] ink = new bool[tones.Length];
    for (int i = 0; i < ink.Length; i++) ink[i] = Math.Abs(tones[i] - ground) > 60;
    return ink;
  }

  // Whether all there is to read in the last picture is already in this one, in its place, and nothing else.
  public static bool Legible(bool[] now, bool[] last) {
    int all = 0, there = 0, other = 0;
    for (int i = 0; i < last.Length; i++) {
      if (last[i]) { all++; if (now[i]) there++; } else if (now[i]) other++;
    }
    return all > 0 && there >= all * 0.95 && other <= all * 0.05;
  }

  static double Apart(float[] a, float[] b) {
    double sum = 0;
    for (int i = 0; i < a.Length; i++) sum += Math.Abs(a[i] - b[i]);
    return sum / a.Length;
  }

  static double Left(bool still, Frame one, Frame last) {
    return still ? Apart(one.Cells, last.Cells) : Apart(one.Hues, last.Hues);
  }

  // The same picture with nothing on it: every cell the colour most of them have.
  static float[] Bare(Frame one) {
    float[] bare = new float[one.Cells.Length], sorted = new float[one.Cells.Length / 3];
    for (int c = 0; c < 3; c++) {
      for (int i = 0; i < sorted.Length; i++) sorted[i] = one.Cells[i * 3 + c];
      Array.Sort(sorted);
      for (int i = 0; i < sorted.Length; i++) bare[i * 3 + c] = sorted[sorted.Length / 2];
    }
    return bare;
  }

  const double Same = 0.05; // mean difference of a cell, out of 255: a caret or a tick of the clock stays under it

  // Looks until nothing moves for `quiet` ms or `most` ms went by. `acted` is when the click or the launch went out.
  static Drawn Told(Frame before, List<Frame> frames, double acted, double quiet) {
    Drawn told = new Drawn { First = -1, Done = -1, Legible = -1, Frames = frames.Count };
    if (frames.Count < 2) return told;
    Frame last = frames[frames.Count - 1];
    for (int i = frames.Count - 1; i >= 0 && Legible(frames[i].Ink, last.Ink); i--) told.Legible = frames[i].At - acted;
    List<double> steps = new List<double>();
    double moved = acted;
    for (int i = 0; i < frames.Count; i++) {
      if (i > 0) {
        steps.Add(frames[i].At - frames[i - 1].At);
        if (Apart(frames[i].Cells, frames[i - 1].Cells) > Same) moved = frames[i].At;
      }
      if (told.First < 0 && Apart(frames[i].Cells, before.Cells) > Same) told.First = frames[i].At - acted;
    }
    steps.Sort();
    told.Step = steps[steps.Count / 2];
    told.Still = last.At - moved >= quiet * 0.9;
    // A still view is held to its own pixels; one that keeps turning, to how much of each colour it shows, which its turning
    // alone moves by less than a quarter. An empty page is close to a page with thin words on it, so the change is never
    // taken as more than what the last picture has drawn over its own background.
    double whole = told.Still
      ? Math.Min(Apart(before.Cells, last.Cells), Apart(Bare(last), last.Cells))
      : Apart(before.Hues, last.Hues);
    if (whole <= 0) return told;
    told.Curve = new double[frames.Count * 2];
    for (int i = 0; i < frames.Count; i++) {
      told.Curve[i * 2] = Math.Round(frames[i].At - acted);
      told.Curve[i * 2 + 1] = Math.Round(Left(told.Still, frames[i], last) / whole, 3);
    }
    for (int i = frames.Count - 1; i >= 0; i--) {
      if (Left(told.Still, frames[i], last) / whole > (told.Still ? 0.05 : 0.25)) break;
      told.Done = frames[i].At - acted;
    }
    return told;
  }

  static List<Frame> Watch(Eye eye, double acted, double quiet, double most) {
    List<Frame> frames = new List<Frame>();
    double moved = acted;
    while (true) {
      Frame now = eye.Look();
      if (frames.Count == 0 || Apart(now.Cells, frames[frames.Count - 1].Cells) > Same) moved = now.At;
      frames.Add(now);
      if (now.At - moved > quiet || now.At - acted > most) return frames;
      Thread.Sleep(1);
    }
  }

  // The pointer is on its target before the clock starts, so a hover is never counted as the view. With whole it looks for
  // as long as most says, as a view that loads with nothing drawn yet looks just like one that is done. Once pressed the
  // pointer goes to asideX and asideY, for a page that does something of its own wherever it is left.
  public static Drawn Click(int x, int y, int left, int top, int width, int height, double quiet, double most, bool whole, int asideX, int asideY) {
    SetCursorPos(x, y);
    Thread.Sleep(400);
    using (Eye eye = new Eye(left, top, width, height)) {
      Frame before = eye.Look();
      double acted = Now();
      Press(x, y);
      if (asideX != x || asideY != y) { Thread.Sleep(30); SetCursorPos(asideX, asideY); }
      return Told(before, Watch(eye, acted, whole ? most : quiet, most), acted, quiet);
    }
  }

  public static Frame Shown(int left, int top, int width, int height) {
    using (Eye eye = new Eye(left, top, width, height)) return eye.Look();
  }

  // Waits until a part of the screen has something written on it that is not what it had before, and that stays as it is
  // for as long as quiet says: the ms it took, or -1.
  public static double Written(Frame before, int left, int top, int width, int height, double quiet, double most) {
    using (Eye eye = new Eye(left, top, width, height)) {
      double from = Now(), since = from;
      Frame last = before;
      while (Now() - from < most) {
        Frame now = eye.Look();
        if (Apart(last.Cells, now.Cells) > 0.3) { last = now; since = Now(); }
        bool written = Apart(before.Cells, now.Cells) > 0.3 && Apart(Bare(now), now.Cells) > 0.3;
        if (written && Now() - since >= quiet) return since - from;
        Thread.Sleep(20);
      }
    }
    return -1;
  }

  public static void Press(int x, int y) {
    SetCursorPos(x, y);
    Input down = new Input(), up = new Input();
    down.What.Mouse.Flags = 2; up.What.Mouse.Flags = 4;
    SendInput(2, new[] { down, up }, Marshal.SizeOf(typeof(Input)));
  }

  public static void Type(char one) {
    Input down = new Input { Type = 1 }, up = new Input { Type = 1 };
    down.What.Key.Scan = one; down.What.Key.Flags = 4;
    up.What.Key.Scan = one; up.What.Key.Flags = 6;
    SendInput(2, new[] { down, up }, Marshal.SizeOf(typeof(Input)));
  }

  // One key, and the ms until its letter is on the strip of the screen its line is in; -1 when it never comes.
  // A caret that blinks changes a column or two of it, and a letter with the words it moves, many.
  public static double Typed(char one, int left, int top, int width, int height, double most) {
    using (Eye eye = new Eye(left, top, width, height)) {
      byte[] before = eye.Whole();
      double acted = Now();
      Type(one);
      while (Now() - acted < most) {
        byte[] now = eye.Whole();
        double at = Now() - acted;
        int columns = 0;
        for (int x = 0; x < width && columns < 5; x++) {
          for (int y = 0; y < height; y++) {
            int pixel = (y * width + x) * 4;
            if (Math.Abs(now[pixel] - before[pixel]) + Math.Abs(now[pixel + 1] - before[pixel + 1]) + Math.Abs(now[pixel + 2] - before[pixel + 2]) < 60) continue;
            columns++;
            break;
          }
        }
        if (columns >= 5) return at;
        Thread.Sleep(1);
      }
    }
    return -1;
  }

  // Turns the wheel over a page until it moves no more, stopping at each screenful as a person who reads it: how many it took.
  public static int Read(int x, int y, int left, int top, int width, int height, int most) {
    SetCursorPos(x, y);
    using (Eye eye = new Eye(left, top, width, height)) {
      Frame was = eye.Look();
      int still = 0;
      for (int turn = 1; turn <= most; turn++) {
        Input down = new Input();
        down.What.Mouse.Flags = 0x0800; down.What.Mouse.Data = unchecked((uint)(-120 * 4));
        SendInput(1, new[] { down }, Marshal.SizeOf(typeof(Input)));
        Thread.Sleep(500);
        Frame now = eye.Look();
        still = Apart(now.Cells, was.Cells) > Same ? 0 : still + 1;
        if (still == 3) return turn - 3;
        was = now;
      }
    }
    return -1;
  }

  // Ctrl and a key, as Ctrl+A.
  public static void Chord(ushort code) {
    Input[] all = new Input[4];
    ushort[] codes = { 0x11, code, code, 0x11 };
    for (int i = 0; i < 4; i++) { all[i].Type = 1; all[i].What.Key.Code = codes[i]; all[i].What.Key.Flags = i < 2 ? 0u : 2u; }
    SendInput(4, all, Marshal.SizeOf(typeof(Input)));
  }

  // ---- the window

  public static IntPtr Window(int process, int wide) {
    IntPtr found = IntPtr.Zero;
    EnumWindows(delegate(IntPtr one, IntPtr extra) {
      uint of; Rect at;
      GetWindowThreadProcessId(one, out of);
      if (of != process || !IsWindowVisible(one) || !GetWindowRect(one, out at) || at.Right - at.Left < wide) return true;
      found = one;
      return false;
    }, IntPtr.Zero);
    return found;
  }

  public static Rect Place(IntPtr window) { Rect at; GetWindowRect(window, out at); return at; }

  public class Launched { public int Process; public double Window; public Drawn Drawn; public Rect At; }

  // From the process being asked for to its window on the screen, and to its content drawn.
  public static Launched Launch(string exe, double quiet, double most) {
    double acted = Now();
    Process one = Process.Start(new ProcessStartInfo(exe) { UseShellExecute = false });
    Launched told = new Launched { Process = one.Id };
    IntPtr window = IntPtr.Zero;
    while (window == IntPtr.Zero) {
      if (Now() - acted > most || one.HasExited) throw new Exception("no window came");
      window = Window(one.Id, 900);
      if (window == IntPtr.Zero) Thread.Sleep(2);
    }
    told.Window = Now() - acted;
    told.At = Place(window);
    using (Eye eye = new Eye(told.At.Left, told.At.Top, told.At.Right - told.At.Left, told.At.Bottom - told.At.Top)) {
      // Against black, as the window has no «before» of its own: what it draws over its background is what counts.
      Frame before = eye.Look();
      Array.Clear(before.Cells, 0, before.Cells.Length);
      told.Drawn = Told(before, Watch(eye, acted, quiet, most), acted, quiet);
    }
    return told;
  }

  // ---- the disk

  // One key, and the ms until the document's file is another one: the page's own wait before saving is in it.
  public static double Saved(string file, char one, double most) {
    long was = File.GetLastWriteTimeUtc(file).Ticks, long1 = new FileInfo(file).Length;
    double acted = Now();
    Type(one);
    while (Now() - acted < most) {
      FileInfo now = new FileInfo(file);
      if (now.Exists && (now.LastWriteTimeUtc.Ticks != was || now.Length != long1)) return Now() - acted;
      Thread.Sleep(1);
    }
    return -1;
  }

  // A thousand reads of 4 KB all over a file that is not in the cache: how the disk is, before a start is blamed on the app.
  public static double Disk(string file) {
    byte[] room = new byte[4096];
    Random where = new Random(1);
    using (FileStream one = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.Read, 4096, FileOptions.RandomAccess)) {
      long pages = one.Length / 4096;
      double from = Now();
      for (int i = 0; i < 1000; i++) { one.Position = (long)(where.NextDouble() * pages) * 4096; one.Read(room, 0, 4096); }
      return Now() - from;
    }
  }

  // ---- the processes

  // The app and everything under it: the WebView's browser, renderers, GPU and utilities, with any a plugin adds.
  public static List<int> Family(int root) {
    Dictionary<int, List<int>> under = new Dictionary<int, List<int>>();
    IntPtr snapshot = CreateToolhelp32Snapshot(2, 0);
    Entry entry = new Entry(); entry.Size = (uint)Marshal.SizeOf(typeof(Entry));
    for (bool more = Process32First(snapshot, ref entry); more; more = Process32Next(snapshot, ref entry)) {
      List<int> list;
      if (!under.TryGetValue((int)entry.Parent, out list)) under[(int)entry.Parent] = list = new List<int>();
      list.Add((int)entry.Id);
    }
    CloseHandle(snapshot);
    if (under.Count == 0) throw new Exception("Windows gave no list of processes");
    List<int> all = new List<int> { root };
    for (int i = 0; i < all.Count; i++) {
      List<int> list;
      if (!under.TryGetValue(all[i], out list)) continue;
      long born = Born(all[i]);
      // Windows gives a number again once its process is gone, and a child keeps the number of a parent long gone:
      // only one born after its parent is its child.
      foreach (int one in list) if (!all.Contains(one) && Born(one) >= born) all.Add(one);
    }
    return all;
  }

  // Zero for a process that is gone or that the system keeps to itself, which is never the app's.
  static long Born(int id) {
    try { using (Process one = Process.GetProcessById(id)) return one.StartTime.Ticks; }
    catch (ArgumentException) { return 0; }
    catch (InvalidOperationException) { return 0; }
    catch (System.ComponentModel.Win32Exception) { return 0; }
  }

  public class Weight { public double WorkingSet, Private, Main; public int Processes; }

  public static Weight Weigh(int root) {
    Weight told = new Weight();
    foreach (int id in Family(root)) {
      try {
        using (Process one = Process.GetProcessById(id)) {
          told.WorkingSet += one.WorkingSet64 / 1048576.0;
          told.Private += one.PrivateMemorySize64 / 1048576.0;
          if (id == root) told.Main = one.WorkingSet64 / 1048576.0;
          told.Processes++;
        }
      } catch (ArgumentException) { } catch (InvalidOperationException) { }
    }
    return told;
  }

  static Dictionary<int, double> Spent(int root) {
    Dictionary<int, double> all = new Dictionary<int, double>();
    foreach (int id in Family(root)) {
      try { using (Process one = Process.GetProcessById(id)) all[id] = one.TotalProcessorTime.TotalMilliseconds; }
      catch (ArgumentException) { } catch (InvalidOperationException) { }
    }
    return all;
  }

  // Percent of one core over `ms`, of every process of the app there at the end.
  public static double Busy(int root, int ms) {
    Dictionary<int, double> was = Spent(root);
    double from = Now();
    Thread.Sleep(ms);
    double sum = 0, took = Now() - from;
    foreach (KeyValuePair<int, double> one in Spent(root)) {
      double before;
      sum += one.Value - (was.TryGetValue(one.Key, out before) ? before : 0);
    }
    return 100 * sum / took;
  }

  // The same work each time, so a busy host shows in it before it shows in the app.
  public static double Pulse() {
    byte[] room = new byte[1 << 20];
    using (System.Security.Cryptography.SHA256 hash = System.Security.Cryptography.SHA256.Create()) {
      double from = Now();
      for (int i = 0; i < 48; i++) hash.ComputeHash(room);
      return Now() - from;
    }
  }
}

// The most private memory the app took, looked at all the time from beside: a peak of a second is over before anyone asks.
public sealed class Scale : IDisposable {
  readonly Thread looking;
  readonly object held = new object();
  volatile bool over;
  double most = -1;

  public Scale(int root) {
    looking = new Thread(delegate() {
      while (!over) {
        try {
          double now = Probe.Weigh(root).Private;
          lock (held) most = Math.Max(most, now);
        } catch (Exception) { }
        Thread.Sleep(100);
      }
    });
    looking.IsBackground = true;
    looking.Start();
  }

  // The most since the last time it was asked.
  public double Taken() { lock (held) { double told = most; most = -1; return told; } }
  public void Dispose() { over = true; looking.Join(); }
}

// `tisty mcp` as an assistant holds it: one line out, one line back, timed between the two.
public class Door {
  readonly Process door;
  readonly StreamWriter to;
  public readonly double Opened;
  public string Said;
  int asked;

  public Door(string exe) {
    double from = Probe.Now();
    door = Process.Start(new ProcessStartInfo(exe, "mcp") {
      UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true, RedirectStandardOutput = true,
      StandardOutputEncoding = Encoding.UTF8
    });
    to = new StreamWriter(door.StandardInput.BaseStream, new UTF8Encoding(false)) { AutoFlush = true, NewLine = "\n" };
    Ask("initialize", "{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":{\"name\":\"claude-code\",\"version\":\"2.0\"}}");
    Opened = Probe.Now() - from;
    to.WriteLine("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");
  }

  // The ms to the answer, whose text stays in `Said` for whoever has to know it was not a refusal.
  public double Ask(string method, string parameters) {
    string id = "\"id\":" + (++asked);
    double from = Probe.Now();
    to.WriteLine("{\"jsonrpc\":\"2.0\"," + id + ",\"method\":\"" + method + "\",\"params\":" + parameters + "}");
    while (true) {
      string line = door.StandardOutput.ReadLine();
      if (line == null) throw new Exception("tisty mcp closed");
      if (!line.Contains(id + ",") && !line.Contains(id + "}")) continue;
      double took = Probe.Now() - from;
      Said = line;
      return took;
    }
  }

  public void Close() { to.Close(); if (!door.WaitForExit(5000)) door.Kill(); }
}
