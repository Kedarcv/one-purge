import { useEffect, useState } from "react";
import { useRamStore } from "../lib/stores/ram";
import { useMonitorStore } from "../lib/stores/monitor";
import { formatBytes } from "../lib/utils/format";

export function RamView() {
  const {
    processes,
    sortBy,
    isPurging,
    fetchProcesses,
    setSortBy,
    killProcess,
    purgeMemory,
  } = useRamStore();
  const snapshot = useMonitorStore((s) => s.snapshot);
  const [confirmKill, setConfirmKill] = useState<number | null>(null);

  useEffect(() => {
    fetchProcesses();
    const interval = setInterval(fetchProcesses, 3000);
    return () => clearInterval(interval);
  }, [fetchProcesses]);

  const handleKill = async (pid: number) => {
    if (confirmKill === pid) {
      await killProcess(pid);
      setConfirmKill(null);
    } else {
      setConfirmKill(pid);
      setTimeout(() => setConfirmKill(null), 3000);
    }
  };

  const memUsedPct = snapshot && snapshot.memory.total_bytes > 0
    ? (snapshot.memory.used_bytes / snapshot.memory.total_bytes) * 100
    : 0;

  return (
    <div className="ram-view">
      <div className="ram-view__header">
        <h2>Memory Manager</h2>
        <button
          className="btn btn--secondary"
          onClick={purgeMemory}
          disabled={isPurging}
        >
          {isPurging ? "Purging..." : "Purge Inactive Memory"}
        </button>
      </div>

      {/* Memory Overview Bar */}
      {snapshot && (
        <div className="ram-overview">
          <div className="ram-overview__bar">
            <div
              className={`ram-overview__fill ${snapshot.memory.pressure === "critical" ? "fill--red" : snapshot.memory.pressure === "warning" ? "fill--yellow" : "fill--green"}`}
              style={{ width: `${memUsedPct}%` }}
            />
          </div>
          <div className="ram-overview__labels">
            <span>{formatBytes(snapshot.memory.used_bytes)} used</span>
            <span>{formatBytes(snapshot.memory.available_bytes)} available</span>
            <span>{formatBytes(snapshot.memory.total_bytes)} total</span>
          </div>
          {snapshot.memory.swap_used_bytes > 0 && (
            <div className="ram-overview__swap">
              Swap: {formatBytes(snapshot.memory.swap_used_bytes)} / {formatBytes(snapshot.memory.swap_total_bytes)}
            </div>
          )}
        </div>
      )}

      {/* Process Table */}
      <div className="process-table">
        <div className="process-table__header">
          <button
            className={`process-col process-col--name ${sortBy === "name" ? "active" : ""}`}
            onClick={() => setSortBy("name")}
          >
            Process
          </button>
          <button
            className={`process-col process-col--pid ${sortBy === "pid" ? "active" : ""}`}
            onClick={() => setSortBy("pid")}
          >
            PID
          </button>
          <button
            className={`process-col process-col--cpu ${sortBy === "cpu" ? "active" : ""}`}
            onClick={() => setSortBy("cpu")}
          >
            CPU %
          </button>
          <button
            className={`process-col process-col--mem ${sortBy === "memory" ? "active" : ""}`}
            onClick={() => setSortBy("memory")}
          >
            Memory
          </button>
          <span className="process-col process-col--action">Action</span>
        </div>
        <div className="process-table__body">
          {processes.map((proc) => (
            <div key={proc.pid} className={`process-row ${proc.is_system ? "process-row--system" : ""}`}>
              <span className="process-col process-col--name" title={proc.name}>
                {proc.name}
              </span>
              <span className="process-col process-col--pid">{proc.pid}</span>
              <span className={`process-col process-col--cpu ${proc.cpu_percent > 80 ? "text-red" : proc.cpu_percent > 50 ? "text-yellow" : ""}`}>
                {proc.cpu_percent.toFixed(1)}%
              </span>
              <span className={`process-col process-col--mem ${proc.memory_bytes > 1e9 ? "text-red" : proc.memory_bytes > 500e6 ? "text-yellow" : ""}`}>
                {formatBytes(proc.memory_bytes)}
              </span>
              <span className="process-col process-col--action">
                {!proc.is_system && (
                  <button
                    className={`btn btn--sm ${confirmKill === proc.pid ? "btn--danger" : "btn--ghost"}`}
                    onClick={() => handleKill(proc.pid)}
                  >
                    {confirmKill === proc.pid ? "Confirm" : "Kill"}
                  </button>
                )}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
