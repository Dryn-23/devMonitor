using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

public static class TreeSample {
    // PROCESSENTRY32W, x64 only
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    struct Entry {
        public int size, usage, pid;
        public long heap;
        public int module, threads, parent, priority, flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst=260)] public string name;
    }
    [DllImport("kernel32")] static extern IntPtr CreateToolhelp32Snapshot(int flags, int unused);
    [DllImport("kernel32")] static extern bool Process32FirstW(IntPtr h, ref Entry e);
    [DllImport("kernel32")] static extern bool Process32NextW(IntPtr h, ref Entry e);
    [DllImport("kernel32")] static extern IntPtr OpenProcess(int rights, bool inherit, int pid);
    [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32")] static extern bool GetProcessTimes(IntPtr h, out long created, out long exit, out long kernel, out long user);
    [DllImport("psapi")] static extern bool GetProcessMemoryInfo(IntPtr h, [Out] long[] info, int size);
    class Sample {
        public IntPtr handle;
        public long created, ticks;
        public string group;
    }
    static Dictionary<int, Entry> Tree(int root) {
        var snapshot = CreateToolhelp32Snapshot(2,0);
        var children = new Dictionary<int,List<Entry>>();
        var found = new Dictionary<int,Entry>();
        try {
            var e = new Entry { size=Marshal.SizeOf(typeof(Entry)) };
            if (!Process32FirstW(snapshot, ref e)) throw new IOException("Process enumeration failed");
            do {
                if (e.pid == root) found[root] = e;
                if (!children.ContainsKey(e.parent)) children[e.parent] = new List<Entry>();
                children[e.parent].Add(e);
            } while (Process32NextW(snapshot, ref e));
        } finally { CloseHandle(snapshot); }
        if (!found.ContainsKey(root)) throw new IOException("Widget closed");
        var ids = new Queue<int>();
        ids.Enqueue(root);
        while (ids.Count != 0) {
            int id = ids.Dequeue();
            if (children.ContainsKey(id)) foreach (var e in children[id]) {
                if (!found.ContainsKey(e.pid)) { found[e.pid] = e; ids.Enqueue(e.pid); }
            }
        }
        return found;
    }
    public static void Run(int root,int seconds,int interval,string path) {
        var open = new Dictionary<int,Sample>();
        long start = DateTime.UtcNow.ToFileTimeUtc();
        var timer = Stopwatch.StartNew();
        using(var writer = new StreamWriter(path)) try {
            writer.WriteLine("ms,cores,pid,group,ws,privateWS,commit,cpuTicks");
            while(true) {
                var tree = Tree(root);
                foreach (var entry in tree.Values) {
                    if (open.ContainsKey(entry.pid)) continue;
                    var handle = OpenProcess(0x1000,false,entry.pid); // QUERY_LIMITED_INFORMATION
                    if (handle == IntPtr.Zero) throw new IOException("Cannot open descendant " + entry.pid);
                    string name = entry.name.ToLowerInvariant();
                    open[entry.pid] = new Sample { handle=handle, group=entry.pid==root ? "host" :
                        name=="msedgewebview2.exe" ? "webview" : name=="codex.exe" ? "codex" : "other" };
                }
                long elapsed = timer.ElapsedMilliseconds;
                foreach(int pid in new List<int>(open.Keys)) {
                    var item = open[pid];
                    long birth, exit, kernel, user;
                    if(!GetProcessTimes(item.handle,out birth,out exit,out kernel,out user))
                        throw new IOException("Cannot get CPU time");
                    long cpu = kernel + user;
                    long delta = item.created == 0 && birth < start ? 0 : cpu-item.ticks;
                    item.created = birth;
                    item.ticks = cpu;
                    var mem = new long[12]; // PROCESS_MEMORY_COUNTERS_EX2: size/faults, then 11 x 64 bits
                    if (exit == 0 && !GetProcessMemoryInfo(item.handle,mem,96)) {
                        if (!GetProcessTimes(item.handle,out birth,out exit,out kernel,out user) || exit==0)
                            throw new IOException("Memory counters unavailable");
                        delta += kernel + user - cpu;
                    }
                    writer.WriteLine(string.Join(",",elapsed,Environment.ProcessorCount,pid,item.group,mem[2],mem[10],mem[9],delta));
                    if (exit != 0) { CloseHandle(item.handle); open.Remove(pid); }
                }
                writer.Flush();
                if (elapsed >= seconds*1000) break;
                Thread.Sleep(Math.Max(1,interval-(int)(timer.ElapsedMilliseconds-elapsed)));
            }
        } finally { foreach(var item in open.Values) CloseHandle(item.handle); }
    }
}
