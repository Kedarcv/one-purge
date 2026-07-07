import { useState, useEffect, useRef, useCallback } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

const VOICE_SERVER = "http://localhost:7860";
const IS_OVERLAY = new URLSearchParams(window.location.search).get("buddy") === "1";

// Cache the window reference for the overlay
let overlayWindow: Awaited<ReturnType<typeof getCurrentWebviewWindow>> | null = null;
if (IS_OVERLAY) {
  try {
    overlayWindow = getCurrentWebviewWindow();
  } catch { /* not in Tauri */ }
}

// State machine — modeled after clawd-on-desk
type BuddyState =
  | "idle"           // default — eye tracking + breathing
  | "idle-reading"   // long-idle easter egg (cloudling has its own GIF)
  | "connecting"     // WebRTC handshake
  | "listening"      // mic open
  | "thinking"       // LLM processing
  | "speaking"       // TTS playing
  | "yawning"        // 60s idle → entry to sleep
  | "dozing"         // post-yawn, light sleep
  | "sleeping"       // deep sleep
  | "waking"         // mouse moved while asleep
  | "poked"          // double-click reaction
  | "flailing"       // rapid-click reaction
  | "error";

type CharacterTheme = "clawd" | "cloudling" | "calico";

// Per-character GIF availability (only what we downloaded)
const HAS_GIF: Record<CharacterTheme, ReadonlySet<string>> = {
  clawd: new Set([
    "idle", "thinking", "typing", "building", "juggling", "conducting",
    "sleeping", "dozing", "yawning",
  ]),
  cloudling: new Set([
    "idle", "idle-reading", "thinking", "typing", "building", "juggling",
    "conducting", "sleeping", "dozing",
  ]),
  calico: new Set([
    "idle", "thinking", "typing", "building", "juggling", "conducting",
    "sleeping",
  ]),
};

function getGif(theme: CharacterTheme, state: BuddyState): string {
  const base = `/buddy/${theme}`;
  const fallback = `${base}-idle.gif`;
  const has = HAS_GIF[theme];

  let slug: string;
  switch (state) {
    case "idle": slug = "idle"; break;
    case "idle-reading":
      slug = has.has("idle-reading") ? "idle-reading" : "idle"; break;
    case "connecting": slug = "thinking"; break;
    case "listening": slug = "idle"; break;
    case "thinking": slug = "thinking"; break;
    case "speaking": slug = "typing"; break;
    case "yawning":
      slug = has.has("yawning") ? "yawning" : "idle"; break;
    case "dozing":
      slug = has.has("dozing") ? "dozing" : "sleeping"; break;
    case "sleeping":
      slug = has.has("sleeping") ? "sleeping" : "idle"; break;
    case "waking":
      slug = has.has("yawning") ? "yawning" : "idle"; break;
    case "poked":
      slug = has.has("juggling") ? "juggling" : "idle"; break;
    case "flailing":
      slug = has.has("conducting") ? "conducting" : "juggling"; break;
    case "error":
      slug = has.has("juggling") ? "juggling" : "idle"; break;
    default: slug = "idle";
  }

  return has.has(slug) ? `${base}-${slug}.gif` : fallback;
}

const CHARACTERS: CharacterTheme[] = ["cloudling", "clawd", "calico"];

// Timings (ms) — modeled after clawd-on-desk's tick.js
const TIMING = {
  IDLE_LOOK_TIMEOUT: 20_000,   // 20s idle → idle-reading easter egg
  IDLE_LOOK_DURATION: 4_000,   // idle-reading plays then returns to idle
  YAWN_TIMEOUT: 60_000,        // 60s idle → yawning
  YAWN_DURATION: 3_000,        // yawning plays for 3s → dozing
  DOZE_TO_SLEEP: 30_000,       // 30s in dozing → sleeping
  WAKE_DURATION: 1_500,        // waking animation length
  POKE_DURATION: 800,          // poke reaction length
  FLAIL_DURATION: 1_600,       // flail reaction length
  RAPID_CLICK_WINDOW: 600,     // multi-click detection window
} as const;

export function Buddy() {
  const [state, setState] = useState<BuddyState>("idle");
  const [charIdx, setCharIdx] = useState(0);
  const character = CHARACTERS[charIdx % CHARACTERS.length];
  const [isDragging, setIsDragging] = useState(false);

  // Body lean toward cursor — distance + direction
  const [tilt, setTilt] = useState({ rot: 0, scale: 1 });

  const pcRef = useRef<RTCPeerConnection | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const containerRef = useRef<HTMLDivElement | null>(null);

  const lastMouseMoveRef = useRef(Date.now());
  const sleepTimerRef = useRef<number | null>(null);
  const idleLookTimerRef = useRef<number | null>(null);
  const transitionTimerRef = useRef<number | null>(null);
  const clickTimesRef = useRef<number[]>([]);
  const stateRef = useRef<BuddyState>(state);

  // Keep stateRef in sync
  useEffect(() => { stateRef.current = state; }, [state]);

  // Helper to schedule a one-shot transition
  const scheduleTransition = useCallback((target: BuddyState, delay: number) => {
    if (transitionTimerRef.current) window.clearTimeout(transitionTimerRef.current);
    transitionTimerRef.current = window.setTimeout(() => {
      transitionTimerRef.current = null;
      setState(target);
    }, delay);
  }, []);

  // ─── Cursor tracking (body lean + scale) ─────────────────────
  useEffect(() => {
    const handleMove = (e: MouseEvent) => {
      lastMouseMoveRef.current = Date.now();

      // Wake up from sleep states on any mouse movement
      const cur = stateRef.current;
      if (cur === "sleeping" || cur === "dozing") {
        setState("waking");
        return;
      }
      if (cur === "yawning") {
        // user came back during yawn — return to idle
        if (transitionTimerRef.current) {
          window.clearTimeout(transitionTimerRef.current);
          transitionTimerRef.current = null;
        }
        setState("idle");
        return;
      }

      // Compute tilt from container center to cursor
      const el = containerRef.current;
      if (!el) return;
      const rect = el.getBoundingClientRect();
      const cx = rect.left + rect.width / 2;
      const cy = rect.top + rect.height / 2;

      const dx = e.clientX - cx;
      const dy = e.clientY - cy;
      const dist = Math.hypot(dx, dy);

      // Tilt: lean horizontally toward cursor (max 6deg, smoothly saturated)
      const norm = Math.tanh(dist / 200);
      const dirX = dist > 0.01 ? dx / dist : 0;
      const rot = dirX * 6 * norm;

      // Distance scale: lean closer for far cursors (1.0 → 1.06)
      // Note: dy unused but kept for clarity / future shadow stretch
      void dy;
      const scale = 1 + Math.min(dist / 800, 0.06);

      setTilt({ rot, scale });
    };

    window.addEventListener("mousemove", handleMove);
    return () => window.removeEventListener("mousemove", handleMove);
  }, []);

  // ─── Sleep sequence: idle → idle-reading → yawning → dozing → sleeping ──
  useEffect(() => {
    if (state !== "idle") {
      // Cancel pending sleep transitions when leaving idle
      if (sleepTimerRef.current) {
        window.clearTimeout(sleepTimerRef.current);
        sleepTimerRef.current = null;
      }
      if (idleLookTimerRef.current) {
        window.clearTimeout(idleLookTimerRef.current);
        idleLookTimerRef.current = null;
      }
      return;
    }

    // 20s idle → idle-reading (long idle easter egg)
    idleLookTimerRef.current = window.setTimeout(() => {
      idleLookTimerRef.current = null;
      if (stateRef.current === "idle" &&
          Date.now() - lastMouseMoveRef.current >= TIMING.IDLE_LOOK_TIMEOUT - 100) {
        setState("idle-reading");
      }
    }, TIMING.IDLE_LOOK_TIMEOUT);

    // 60s idle → yawning
    sleepTimerRef.current = window.setTimeout(() => {
      sleepTimerRef.current = null;
      if (stateRef.current === "idle" &&
          Date.now() - lastMouseMoveRef.current >= TIMING.YAWN_TIMEOUT - 100) {
        setState("yawning");
      }
    }, TIMING.YAWN_TIMEOUT);

    return () => {
      if (sleepTimerRef.current) window.clearTimeout(sleepTimerRef.current);
      if (idleLookTimerRef.current) window.clearTimeout(idleLookTimerRef.current);
    };
  }, [state]);

  // ─── State chain auto-transitions ───────────────────────────
  useEffect(() => {
    switch (state) {
      case "idle-reading":
        scheduleTransition("idle", TIMING.IDLE_LOOK_DURATION);
        break;
      case "yawning":
        scheduleTransition("dozing", TIMING.YAWN_DURATION);
        break;
      case "dozing":
        scheduleTransition("sleeping", TIMING.DOZE_TO_SLEEP);
        break;
      case "waking":
        scheduleTransition("idle", TIMING.WAKE_DURATION);
        break;
      case "poked":
        scheduleTransition("idle", TIMING.POKE_DURATION);
        break;
      case "flailing":
        scheduleTransition("idle", TIMING.FLAIL_DURATION);
        break;
      case "error":
        scheduleTransition("idle", 2_000);
        break;
    }
  }, [state, scheduleTransition]);

  // ─── WebRTC voice connection ────────────────────────────────
  const closeConnection = useCallback(() => {
    try { pcRef.current?.close(); } catch { /* ignore */ }
    pcRef.current = null;
    streamRef.current?.getTracks().forEach((t) => { try { t.stop(); } catch { /* ignore */ } });
    streamRef.current = null;
  }, []);

  // Poll the voice server until it answers /health, up to ~15s. The sidecar
  // takes a few seconds to boot when the app launches.
  const waitForVoiceServer = useCallback(async (timeoutMs = 15_000): Promise<Response> => {
    const start = Date.now();
    let lastErr: unknown = null;
    while (Date.now() - start < timeoutMs) {
      try {
        const resp = await fetch(`${VOICE_SERVER}/ice`, {
          signal: AbortSignal.timeout(2_000),
        });
        if (resp.ok) return resp;
      } catch (err) {
        lastErr = err;
      }
      await new Promise((r) => setTimeout(r, 500));
    }
    throw new Error(`Voice server not ready after ${timeoutMs}ms: ${lastErr}`);
  }, []);

  const toggleVoice = useCallback(async () => {
    // Any active or connecting state → tear down and return to idle
    if (
      state === "listening" || state === "speaking" ||
      state === "thinking" || state === "connecting"
    ) {
      closeConnection();
      setState("idle");
      return;
    }

    // Defensive: kill any leftover connection before starting a fresh one
    closeConnection();

    setState("connecting");
    try {
      const iceResp = await waitForVoiceServer();
      const iceData = await iceResp.json();

      const pc = new RTCPeerConnection({ iceServers: iceData.iceServers });
      pcRef.current = pc;

      // Create data channel BEFORE offer (Pipecat SmallWebRTC requires it)
      const dc = pc.createDataChannel("data", { ordered: true });
      dc.onopen = () => console.log("Julie: data channel open");
      dc.onmessage = (e) => console.log("Julie: data", e.data);

      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      streamRef.current = stream;
      stream.getTracks().forEach((track) => pc.addTrack(track, stream));

      const audioEl = document.createElement("audio");
      audioEl.autoplay = true;
      pc.ontrack = (event) => {
        audioEl.srcObject = event.streams[0];
        setState("listening");
      };

      const offer = await pc.createOffer();
      await pc.setLocalDescription(offer);

      await new Promise<void>((resolve) => {
        if (pc.iceGatheringState === "complete") resolve();
        else {
          pc.onicegatheringstatechange = () => {
            if (pc.iceGatheringState === "complete") resolve();
          };
          setTimeout(resolve, 3000);
        }
      });

      const resp = await fetch(`${VOICE_SERVER}/api/offer`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          sdp: pc.localDescription?.sdp,
          type: pc.localDescription?.type,
        }),
      });

      const answer = await resp.json();
      await pc.setRemoteDescription(new RTCSessionDescription(answer));

      pc.oniceconnectionstatechange = () => {
        if (
          pc.iceConnectionState === "disconnected" ||
          pc.iceConnectionState === "failed" ||
          pc.iceConnectionState === "closed"
        ) {
          closeConnection();
          setState("idle");
        }
      };

      setState("listening");
    } catch (err) {
      console.error("Julie voice connect failed:", err);
      closeConnection();
      setState("error");
    }
  }, [state, closeConnection, waitForVoiceServer]);

  const isActive = state === "listening" || state === "speaking" || state === "thinking";
  const isAsleep = state === "sleeping" || state === "dozing";

  // ─── Click handler with poke / flail detection ──────────────
  const handleClick = useCallback(() => {
    if (isDragging) return;

    const now = Date.now();
    clickTimesRef.current = clickTimesRef.current.filter(
      (t) => now - t < TIMING.RAPID_CLICK_WINDOW
    );
    clickTimesRef.current.push(now);
    const recent = clickTimesRef.current.length;

    // Asleep → wake first, ignore other intents
    if (isAsleep) {
      setState("waking");
      return;
    }

    if (recent >= 4) {
      // Rapid clicks → flail
      clickTimesRef.current = [];
      setState("flailing");
      return;
    }

    if (recent === 2 && state === "idle") {
      // Double-click on idle → poke reaction
      setState("poked");
      return;
    }

    if (recent === 1) {
      // Single click → toggle voice
      toggleVoice();
    }
  }, [isDragging, isAsleep, state, toggleVoice]);

  // ─── Drag (Tauri native window drag) ────────────────────────
  const handleMouseDown = useCallback(async (e: React.MouseEvent) => {
    if (e.button !== 0) return; // only left button drags

    if (IS_OVERLAY && overlayWindow) {
      e.preventDefault();
      setIsDragging(true);
      try {
        await overlayWindow.startDragging();
      } catch { /* drag cancelled */ }
      // Small delay so click handler can detect drag-vs-click
      window.setTimeout(() => setIsDragging(false), 100);
    }
  }, []);

  // Visual transform — only apply tilt during idle-ish states
  const showTilt = state === "idle" || state === "idle-reading" || state === "listening";
  const transform = showTilt
    ? `rotate(${tilt.rot.toFixed(2)}deg) scale(${tilt.scale.toFixed(3)})`
    : "rotate(0deg) scale(1)";

  return (
    <div
      ref={containerRef}
      className={[
        "buddy",
        `buddy--${state}`,
        isActive && "buddy--glow",
        isAsleep && "buddy--asleep",
        IS_OVERLAY && "buddy--overlay",
        isDragging && "buddy--dragging",
      ].filter(Boolean).join(" ")}
      onClick={handleClick}
      onContextMenu={(e) => { e.preventDefault(); setCharIdx((i) => i + 1); }}
      onMouseDown={handleMouseDown}
      title={`Julie (${character}) — Click: talk · Double-click: poke · Right click: switch · Drag: move`}
    >
      <img
        src={getGif(character, state)}
        alt={`Julie — ${state}`}
        className="buddy__character"
        style={{ transform, transition: "transform 0.25s ease-out" }}
        draggable={false}
      />

      {isActive && <div className="buddy__ring buddy__ring--active" />}
      {state === "connecting" && <div className="buddy__ring buddy__ring--connecting" />}
      {state === "error" && <div className="buddy__ring buddy__ring--error" />}
    </div>
  );
}
