import { useEffect, useState } from "react";
import { useScanStore } from "./lib/stores/scan";
import { useCleanupStore } from "./lib/stores/cleanup";
import { Sidebar, type AppView } from "./components/Sidebar";
import { Dashboard } from "./components/Dashboard";
import { EmptyState } from "./components/EmptyState";
import { ScanView } from "./components/ScanView";
import { CleanupBar } from "./components/CleanupBar";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { CleanupProgressModal } from "./components/CleanupProgress";
import { CompletionScreen } from "./components/CompletionScreen";
import { AuditLog } from "./components/AuditLog";
import { Guide } from "./components/Guide";
import { RamView } from "./components/RamView";
import { AiChat } from "./components/AiChat";
import { OptimizerView } from "./components/OptimizerView";
import { SettingsView } from "./components/SettingsView";
import { Buddy } from "./components/Buddy";

// If loaded in the buddy overlay window, only render the buddy
const isBuddyWindow = new URLSearchParams(window.location.search).get("buddy") === "1";

function App() {
  if (isBuddyWindow) {
    return <Buddy />;
  }
  const [view, setView] = useState<AppView>("dashboard");
  const { result, isScanning, loadCachedScan } = useScanStore();
  const cleanupView = useCleanupStore((s) => s.view);

  useEffect(() => {
    loadCachedScan();
  }, [loadCachedScan]);

  const renderPage = () => {
    switch (view) {
      case "dashboard":
        return <Dashboard />;
      case "disk":
        return !result && !isScanning ? <EmptyState /> : <ScanView />;
      case "ram":
        return <RamView />;
      case "ai":
        return <AiChat />;
      case "optimizer":
        return <OptimizerView />;
      case "audit":
        return <AuditLog />;
      case "guide":
        return <Guide />;
      case "settings":
        return <SettingsView />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <div className="app app--sidebar">
      <Sidebar view={view} onViewChange={setView} />

      <main className="main">
        {renderPage()}
      </main>

      {view === "disk" && cleanupView === "idle" && <CleanupBar />}
      {cleanupView === "confirming" && <ConfirmDialog />}
      {cleanupView === "cleaning" && <CleanupProgressModal />}
      {cleanupView === "completed" && <CompletionScreen />}
    </div>
  );
}

export default App;
