import { useEffect, useState } from "react";
import { useOptimizerStore } from "../lib/stores/optimizer";

export function OptimizerView() {
  const {
    startupItems,
    launchAgents,
    maintenanceResults,
    isLoadingStartup,
    isLoadingAgents,
    isRunningMaintenance,
    fetchStartupItems,
    fetchLaunchAgents,
    runMaintenance,
    flushDns,
  } = useOptimizerStore();
  const [dnsMessage, setDnsMessage] = useState<string | null>(null);
  const [tab, setTab] = useState<"startup" | "agents" | "maintenance">("startup");

  useEffect(() => {
    fetchStartupItems();
    fetchLaunchAgents();
  }, [fetchStartupItems, fetchLaunchAgents]);

  const handleFlushDns = async () => {
    const msg = await flushDns();
    setDnsMessage(msg);
    setTimeout(() => setDnsMessage(null), 3000);
  };

  return (
    <div className="optimizer">
      <div className="optimizer__header">
        <h2>System Optimizer</h2>
      </div>

      {/* Quick Actions */}
      <div className="optimizer__quick">
        <button className="btn btn--secondary" onClick={handleFlushDns}>
          Flush DNS Cache
        </button>
        <button
          className="btn btn--secondary"
          onClick={() => runMaintenance(["daily", "weekly", "monthly"])}
          disabled={isRunningMaintenance}
        >
          {isRunningMaintenance ? "Running..." : "Run Maintenance Scripts"}
        </button>
        {dnsMessage && <span className="optimizer__toast">{dnsMessage}</span>}
      </div>

      {maintenanceResults.length > 0 && (
        <div className="optimizer__results">
          {maintenanceResults.map((r) => (
            <div key={r.script} className={`optimizer__result ${r.success ? "result--ok" : "result--fail"}`}>
              <strong>{r.script}</strong>: {r.success ? "✓ Completed" : `✗ ${r.output}`}
            </div>
          ))}
        </div>
      )}

      {/* Tabs */}
      <div className="optimizer__tabs">
        <button className={`tab ${tab === "startup" ? "active" : ""}`} onClick={() => setTab("startup")}>
          Startup Items ({startupItems.length})
        </button>
        <button className={`tab ${tab === "agents" ? "active" : ""}`} onClick={() => setTab("agents")}>
          Launch Agents ({launchAgents.length})
        </button>
      </div>

      {/* Startup Items */}
      {tab === "startup" && (
        <div className="optimizer__list">
          {isLoadingStartup ? (
            <p className="text-muted">Loading startup items...</p>
          ) : startupItems.length === 0 ? (
            <p className="text-muted">No startup items found.</p>
          ) : (
            startupItems.map((item) => (
              <div key={item.id} className="optimizer__item">
                <div className="optimizer__item-info">
                  <span className="optimizer__item-name">{item.name}</span>
                  <span className="optimizer__item-path">{item.path}</span>
                </div>
                <span className={`badge ${item.enabled ? "badge--green" : "badge--muted"}`}>
                  {item.enabled ? "Active" : "Disabled"}
                </span>
              </div>
            ))
          )}
        </div>
      )}

      {/* Launch Agents */}
      {tab === "agents" && (
        <div className="optimizer__list">
          {isLoadingAgents ? (
            <p className="text-muted">Loading launch agents...</p>
          ) : launchAgents.length === 0 ? (
            <p className="text-muted">No launch agents found.</p>
          ) : (
            launchAgents.map((agent) => (
              <div key={agent.label} className="optimizer__item">
                <div className="optimizer__item-info">
                  <span className="optimizer__item-name">{agent.label}</span>
                  <span className="optimizer__item-path">{agent.path}</span>
                </div>
                <div className="optimizer__item-badges">
                  <span className={`badge ${agent.is_running ? "badge--green" : "badge--muted"}`}>
                    {agent.is_running ? "Running" : "Stopped"}
                  </span>
                  <span className="badge badge--outline">{agent.kind.replace("_", " ")}</span>
                </div>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
