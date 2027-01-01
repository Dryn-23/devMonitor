import { readFileSync } from "node:fs";
for (const file of process.argv.slice(2).filter(a=>a!=="--details")) {
  const frames = new Map(),
    groups = {},
    pids = new Map();
  const lifetimes=new Map();
  let cores;
  for (const row of readFileSync(file, "utf8").trim().split(/\r?\n/).slice(1)) {
    const [time, n, pid, group, ws, priv, commit, ticks] = row.split(",");
    cores = +n;
    const frame = frames.get(+time) ?? {
      ws: 0,
      private: 0,
      commit: 0,
      codex: 0,
      count: 0,
    };
    frames.set(+time, frame);
    frame.cpu=(frame.cpu??0)+Number(ticks)/1e7;
    const instance=lifetimes.get(pid)??{group,first:+time,sum:0,samples:0};
    if(+ws>0 || +commit>0){instance.last=+time;instance.sum+=priv/2**20;instance.samples++;lifetimes.set(pid,instance)}
    const product = (groups[group] ??= {
      cpu: 0,
      private: 0,
      peak: 0,
      ids: new Set(),
    });
    product.ids.add(pid);
    product.cpu += +ticks / 1e7;
    product.private += +priv / 2 ** 20;
    frame[group + "WS"] = (frame[group + "WS"] || 0) + priv / 2 ** 20;
    product.peak = Math.max(product.peak, frame[group + "WS"]);
    pids.set(pid, Math.max(pids.get(pid) ?? 0, priv / 2 ** 20));
    frame.ws += ws / 2 ** 20;
    frame.private += priv / 2 ** 20;
    frame.commit += commit / 2 ** 20;
    // A live, paged-out process can have zero resident bytes. Exit rows
    // are all-zero for memory but can still carry a final CPU delta.
    if (+ws > 0 || +commit > 0) {
      frame.count++;
      if (group === "codex") frame.codex++;
    }
  }
  const times = [...frames.keys()],
    all = [...frames.values()],
    elapsed = (times.at(-1) - times[0]) / 1000;
  const fmt = (n) => +n.toFixed(3);
  if(process.argv.includes("--details")) console.table([...lifetimes].map(([pid,v])=>({pid,group:v.group,firstMs:v.first,lastMs:v.last,meanMiB:fmt(v.sum/v.samples),peakMiB:fmt(pids.get(pid))})));
  const stats = (items) => {
    if (!items.length) return {};
    const data = { samples: items.length };
    for (const field of ["ws", "private", "commit", "count", "codex"]) {
      const v = items.map((x) => x[field]).sort((a, b) => a - b);
      data[field] = [
        fmt(v.reduce((a, b) => a + b, 0) / v.length),
        fmt(v[Math.floor(0.95 * v.length)]),
        fmt(v.at(-1)),
      ];
    }
    return data;
  };
  console.log(file, {
    cores,
    peakMachineCPUPercent:fmt(all.reduce((peak,f,i)=>i?Math.max(peak,100000*f.cpu/cores/Math.max(1,times[i]-times[i-1])):peak,0)),
    elapsed,
    machineCPUPercent: +(
      (100 * Object.values(groups).reduce((s, p) => s + p.cpu, 0)) /
      elapsed /
      cores
    ).toFixed(5),
  });
  console.log("Mean / p95 / max (MiB or count)", {
    all: stats(all),
    noCodex: stats(all.filter((f) => !f.codex)),
    codexPresent: stats(all.filter((f) => f.codex)),
  });
  for (const [key, g] of Object.entries(groups))
    console.log(key, {
      cpuSeconds: fmt(g.cpu),
      averagePrivate: fmt(g.private / all.length),
      peakPrivate: fmt(g.peak),
      individualPeaks: [...g.ids].map((id) => fmt(pids.get(id))),
    });
  if (!all.some((x) => x.private > 0))
    throw Error("Private working set counters unavailable");
}
