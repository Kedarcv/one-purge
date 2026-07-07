import { useEffect, useRef, useState } from "react";
import { useAiStore } from "../lib/stores/ai";

/** Lightweight markdown-ish renderer: handles bold, bullets, code, and line breaks */
function FormattedText({ text }: { text: string }) {
  const lines = text.split("\n");
  return (
    <div className="formatted-text">
      {lines.map((line, i) => {
        // Bullet points
        const isBullet = /^[\s]*[-•*]\s/.test(line);
        // Severity tags from agent
        const isCrit = line.includes("[CRIT]");
        const isWarn = line.includes("[WARN]");

        // Inline formatting: **bold** → <strong>, `code` → <code>
        const parts = line.split(/(\*\*[^*]+\*\*|`[^`]+`)/g).map((part, j) => {
          if (part.startsWith("**") && part.endsWith("**")) {
            return <strong key={j}>{part.slice(2, -2)}</strong>;
          }
          if (part.startsWith("`") && part.endsWith("`")) {
            return <code key={j} className="inline-code">{part.slice(1, -1)}</code>;
          }
          return part;
        });

        const className = [
          isBullet ? "fmt-bullet" : "",
          isCrit ? "fmt-crit" : "",
          isWarn ? "fmt-warn" : "",
        ].filter(Boolean).join(" ");

        return (
          <div key={i} className={className || undefined}>
            {parts}
          </div>
        );
      })}
    </div>
  );
}

export function AiChat() {
  const {
    messages,
    isLoading,
    connectionStatus,
    analysisResult,
    isAnalyzing,
    insights,
    sendMessage,
    checkConnection,
    analyzeSystem,
    setApiKey,
    clearChat,
  } = useAiStore();
  const [input, setInput] = useState("");
  const [showKeyInput, setShowKeyInput] = useState(false);
  const [keyInput, setKeyInput] = useState("");
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const startListeningForInsights = useAiStore((s) => s.startListeningForInsights);

  useEffect(() => {
    checkConnection();
    startListeningForInsights();
  }, [checkConnection, startListeningForInsights]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const handleSend = async () => {
    if (!input.trim() || isLoading) return;
    const msg = input.trim();
    setInput("");
    await sendMessage(msg);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const handleSetKey = async () => {
    if (!keyInput.trim()) return;
    await setApiKey(keyInput.trim());
    setKeyInput("");
    setShowKeyInput(false);
  };

  return (
    <div className="ai-chat">
      <div className="ai-chat__header">
        <div>
          <h2>AI Assistant</h2>
          <span className={`ai-status ${connectionStatus?.connected ? "ai-status--ok" : "ai-status--off"}`}>
            {connectionStatus?.connected
              ? `Connected — ${connectionStatus.model}`
              : connectionStatus?.error || "Not connected"}
          </span>
        </div>
        <div className="ai-chat__actions">
          <button className="btn btn--secondary" onClick={analyzeSystem} disabled={isAnalyzing}>
            {isAnalyzing ? "Analyzing..." : "Analyze System"}
          </button>
          <button className="btn btn--ghost" onClick={() => setShowKeyInput(!showKeyInput)}>
            API Key
          </button>
          <button className="btn btn--ghost" onClick={clearChat}>
            Clear
          </button>
        </div>
      </div>

      {showKeyInput && (
        <div className="ai-chat__key-input">
          <input
            type="password"
            placeholder="Enter NVIDIA API key..."
            value={keyInput}
            onChange={(e) => setKeyInput(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleSetKey()}
          />
          <button className="btn btn--primary btn--sm" onClick={handleSetKey}>
            Save
          </button>
        </div>
      )}

      {/* Proactive Insights from background agents */}
      {insights.length > 0 && (
        <div className="ai-chat__insights">
          <h3>Live Insights</h3>
          {insights.map((insight, i) => (
            <div key={i} className={`insight insight--${insight.includes("[CRIT]") ? "crit" : insight.includes("[WARN]") ? "warn" : "info"}`}>
              <FormattedText text={insight} />
            </div>
          ))}
        </div>
      )}

      {analysisResult && (
        <div className="ai-chat__analysis">
          <h3>System Analysis</h3>
          <div className="ai-chat__analysis-content">
            <FormattedText text={analysisResult} />
          </div>
        </div>
      )}

      <div className="ai-chat__messages">
        {messages.length === 0 && (
          <div className="ai-chat__empty">
            <p>Ask me anything about your system.</p>
            <div className="ai-chat__suggestions">
              <button onClick={() => sendMessage("What's using the most RAM right now?")}>
                What's using the most RAM?
              </button>
              <button onClick={() => sendMessage("How can I free up disk space?")}>
                How can I free up disk space?
              </button>
              <button onClick={() => sendMessage("Is my system running optimally?")}>
                Is my system running well?
              </button>
              <button onClick={() => sendMessage("Create an optimization plan for my Mac")}>
                Create an optimization plan
              </button>
            </div>
          </div>
        )}
        {messages.map((msg, i) => (
          <div key={i} className={`ai-msg ai-msg--${msg.role}`}>
            <div className="ai-msg__role">{msg.role === "user" ? "You" : "OnePurge AI"}</div>
            <div className="ai-msg__content">
              {msg.role === "user" ? msg.content : <FormattedText text={msg.content} />}
            </div>
          </div>
        ))}
        {isLoading && (
          <div className="ai-msg ai-msg--assistant">
            <div className="ai-msg__role">OnePurge AI</div>
            <div className="ai-msg__content ai-msg--loading">Thinking...</div>
          </div>
        )}
        <div ref={messagesEndRef} />
      </div>

      <div className="ai-chat__input">
        <textarea
          placeholder="Ask about your system..."
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={handleKeyDown}
          rows={1}
          disabled={!connectionStatus?.connected}
        />
        <button
          className="btn btn--primary"
          onClick={handleSend}
          disabled={!input.trim() || isLoading || !connectionStatus?.connected}
        >
          Send
        </button>
      </div>
    </div>
  );
}
