import { useState } from "react";
import { useAiStore } from "../lib/stores/ai";
import { useThemeStore } from "../lib/stores/theme";

export function SettingsView() {
  const { connectionStatus, setApiKey, checkConnection } = useAiStore();
  const { theme, toggle } = useThemeStore();
  const [keyInput, setKeyInput] = useState("");
  const [saved, setSaved] = useState(false);

  const handleSaveKey = async () => {
    if (!keyInput.trim()) return;
    await setApiKey(keyInput.trim());
    setKeyInput("");
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div className="settings">
      <h2>Settings</h2>

      <section className="settings__section">
        <h3>Appearance</h3>
        <div className="settings__row">
          <span>Theme</span>
          <button className="btn btn--secondary" onClick={toggle}>
            {theme === "dark" ? "Switch to Light" : "Switch to Dark"}
          </button>
        </div>
      </section>

      <section className="settings__section">
        <h3>AI Configuration</h3>
        <div className="settings__row">
          <span>NVIDIA API Status</span>
          <span className={connectionStatus?.connected ? "text-green" : "text-red"}>
            {connectionStatus?.connected ? "Connected" : "Not connected"}
          </span>
        </div>
        <div className="settings__row settings__row--col">
          <label>NVIDIA API Key</label>
          <div className="settings__input-row">
            <input
              type="password"
              placeholder="nvapi-..."
              value={keyInput}
              onChange={(e) => setKeyInput(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && handleSaveKey()}
            />
            <button className="btn btn--primary btn--sm" onClick={handleSaveKey}>
              {saved ? "✓ Saved" : "Save"}
            </button>
          </div>
          <span className="text-muted text-sm">
            Get your key from{" "}
            <a href="https://build.nvidia.com" target="_blank" rel="noreferrer">
              build.nvidia.com
            </a>
          </span>
        </div>
        <div className="settings__row">
          <span>Test Connection</span>
          <button className="btn btn--secondary btn--sm" onClick={checkConnection}>
            Test
          </button>
        </div>
      </section>

      <section className="settings__section">
        <h3>About</h3>
        <div className="settings__row">
          <span>Version</span>
          <span className="text-muted">0.2.0</span>
        </div>
        <div className="settings__row">
          <span>AI Models</span>
          <span className="text-muted">NVIDIA NIM (Llama 3.3 70B, Mistral Nemotron)</span>
        </div>
      </section>
    </div>
  );
}
