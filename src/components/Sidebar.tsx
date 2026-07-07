import { useThemeStore } from "../lib/stores/theme";
import { useMonitorStore } from "../lib/stores/monitor";
import { formatBytes } from "../lib/utils/format";
// VoiceButton replaced by floating Buddy widget

export type AppView =
  | "dashboard"
  | "disk"
  | "ram"
  | "ai"
  | "optimizer"
  | "audit"
  | "guide"
  | "settings";

interface Props {
  view: AppView;
  onViewChange: (view: AppView) => void;
}

const NAV_ITEMS: { id: AppView; label: string; icon: string }[] = [
  { id: "dashboard", label: "Dashboard", icon: "◉" },
  { id: "disk", label: "Disk", icon: "◔" },
  { id: "ram", label: "RAM", icon: "⬡" },
  { id: "ai", label: "AI", icon: "✦" },
  { id: "optimizer", label: "Optimize", icon: "⚡" },
  { id: "audit", label: "History", icon: "☰" },
  { id: "guide", label: "Guide", icon: "?" },
];

export function Sidebar({ view, onViewChange }: Props) {
  const { theme, toggle } = useThemeStore();
  const snapshot = useMonitorStore((s) => s.snapshot);

  return (
    <aside className="sidebar">
      <div className="sidebar__header">
        <span className="sidebar__logo">◈</span>
        <span className="sidebar__title">OnePurge</span>
      </div>

      <nav className="sidebar__nav">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.id}
            className={`sidebar__item ${view === item.id ? "active" : ""}`}
            onClick={() => onViewChange(item.id)}
          >
            <span className="sidebar__icon">{item.icon}</span>
            <span className="sidebar__label">{item.label}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar__footer">
        <button
          className={`sidebar__item ${view === "settings" ? "active" : ""}`}
          onClick={() => onViewChange("settings")}
        >
          <span className="sidebar__icon">⚙</span>
          <span className="sidebar__label">Settings</span>
        </button>
        <button className="sidebar__item" onClick={toggle}>
          <span className="sidebar__icon">{theme === "dark" ? "☀" : "☽"}</span>
          <span className="sidebar__label">{theme === "dark" ? "Light" : "Dark"}</span>
        </button>
      </div>

      {snapshot && (
        <div className="sidebar__stats">
          <div className="sidebar__stat">
            <span className="sidebar__stat-label">CPU</span>
            <span className="sidebar__stat-value">{snapshot.cpu.usage_percent.toFixed(0)}%</span>
          </div>
          <div className="sidebar__stat">
            <span className="sidebar__stat-label">RAM</span>
            <span className="sidebar__stat-value">
              {snapshot.memory.total_bytes > 0
                ? ((snapshot.memory.used_bytes / snapshot.memory.total_bytes) * 100).toFixed(0)
                : 0}%
            </span>
          </div>
          <div className="sidebar__stat">
            <span className="sidebar__stat-label">Free</span>
            <span className="sidebar__stat-value">{formatBytes(snapshot.memory.available_bytes)}</span>
          </div>
        </div>
      )}
    </aside>
  );
}
