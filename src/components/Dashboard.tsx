import { useEffect } from "react";
import { useMonitorStore } from "../lib/stores/monitor";
import { useScanStore } from "../lib/stores/scan";
import { formatBytes } from "../lib/utils/format";

export function Dashboard() {
  const { snapshot, history, startListening } = useMonitorStore();
  const { result, isScanning, startScan } = useScanStore();

  useEffect(() => {
    startListening();
  }, [startListening]);

  return (
    <div className="dashboard">
      <div className="dashboard__header">
        <h2>System Overview</h2>
        <button className="btn btn--primary" onClick={startScan} disabled={isScanning}>
          {isScanning ? "Scanning..." : "Scan Disk"}
        </button>
      </div>

      <div className="dashboard__grid">
        {/* CPU Card */}
        <div className="dash-card">
          <div className="dash-card__header">
            <span className="dash-card__icon">◉</span>
            <span className="dash-card__title">CPU</span>
          </div>
          <div className="dash-card__value">
            {snapshot ? `${snapshot.cpu.usage_percent.toFixed(1)}%` : "—"}
          </div>
          <div className="dash-card__sub">
            {snapshot ? `${snapshot.cpu.per_core.length} cores @ ${snapshot.cpu.frequency_mhz} MHz` : "Loading..."}
          </div>
          <Sparkline data={history.map((h) => h.cpu.usage_percent)} color="var(--color-green)" />
        </div>

        {/* RAM Card */}
        <div className="dash-card">
          <div className="dash-card__header">
            <span className="dash-card__icon">⬡</span>
            <span className="dash-card__title">Memory</span>
          </div>
          <div className="dash-card__value">
            {snapshot
              ? `${formatBytes(snapshot.memory.used_bytes)} / ${formatBytes(snapshot.memory.total_bytes)}`
              : "—"}
          </div>
          <div className={`dash-card__sub ${snapshot?.memory.pressure === "critical" ? "text-red" : snapshot?.memory.pressure === "warning" ? "text-yellow" : ""}`}>
            {snapshot ? `Pressure: ${snapshot.memory.pressure}` : "Loading..."}
          </div>
          <Sparkline
            data={history.map((h) =>
              h.memory.total_bytes > 0
                ? (h.memory.used_bytes / h.memory.total_bytes) * 100
                : 0,
            )}
            color="var(--color-yellow)"
          />
        </div>

        {/* Network Card */}
        <div className="dash-card">
          <div className="dash-card__header">
            <span className="dash-card__icon">↕</span>
            <span className="dash-card__title">Network</span>
          </div>
          <div className="dash-card__value">
            {snapshot
              ? `↓ ${formatBytes(snapshot.network.rx_bytes_per_sec)}/s`
              : "—"}
          </div>
          <div className="dash-card__sub">
            {snapshot ? `↑ ${formatBytes(snapshot.network.tx_bytes_per_sec)}/s` : ""}
          </div>
          <Sparkline data={history.map((h) => h.network.rx_bytes_per_sec / 1024)} color="var(--color-accent)" />
        </div>

        {/* Disk Summary Card */}
        <div className="dash-card">
          <div className="dash-card__header">
            <span className="dash-card__icon">◔</span>
            <span className="dash-card__title">Disk Clutter</span>
          </div>
          <div className="dash-card__value">
            {result ? formatBytes(result.total_bytes) : "Not scanned"}
          </div>
          <div className="dash-card__sub">
            {result ? `${result.categories.length} categories found` : "Run a scan to check"}
          </div>
        </div>
      </div>

      {/* Thermal State */}
      {snapshot && snapshot.thermal_state !== "nominal" && (
        <div className={`dashboard__alert ${snapshot.thermal_state === "critical" ? "alert--red" : "alert--yellow"}`}>
          ⚠ Thermal state: <strong>{snapshot.thermal_state}</strong> — your Mac may be throttling performance.
        </div>
      )}
    </div>
  );
}

// Simple SVG sparkline component
function Sparkline({ data, color }: { data: number[]; color: string }) {
  if (data.length < 2) return <div className="sparkline sparkline--empty" />;

  const width = 200;
  const height = 40;
  const max = Math.max(...data, 1);
  const min = Math.min(...data, 0);
  const range = max - min || 1;

  const points = data.map((v, i) => {
    const x = (i / (data.length - 1)) * width;
    const y = height - ((v - min) / range) * height;
    return `${x},${y}`;
  });

  return (
    <svg className="sparkline" viewBox={`0 0 ${width} ${height}`} preserveAspectRatio="none">
      <polyline
        fill="none"
        stroke={color}
        strokeWidth="2"
        points={points.join(" ")}
      />
    </svg>
  );
}
