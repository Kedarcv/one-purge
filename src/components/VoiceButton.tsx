import { useState, useRef, useCallback } from "react";

const VOICE_SERVER = "http://localhost:7860";

export function VoiceButton() {
  const [state, setState] = useState<"idle" | "connecting" | "active" | "error">("idle");
  const pcRef = useRef<RTCPeerConnection | null>(null);
  const streamRef = useRef<MediaStream | null>(null);

  const connect = useCallback(async () => {
    if (state === "active") {
      disconnect();
      return;
    }

    setState("connecting");

    try {
      // Get ICE config
      const iceResp = await fetch(`${VOICE_SERVER}/ice`);
      const iceData = await iceResp.json();

      const pc = new RTCPeerConnection({ iceServers: iceData.iceServers });
      pcRef.current = pc;

      // Get mic access
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      streamRef.current = stream;
      stream.getTracks().forEach((track) => pc.addTrack(track, stream));

      // Handle incoming audio
      const audioEl = document.createElement("audio");
      audioEl.autoplay = true;
      pc.ontrack = (event) => {
        audioEl.srcObject = event.streams[0];
      };

      // Create offer
      const offer = await pc.createOffer();
      await pc.setLocalDescription(offer);

      // Wait for ICE gathering
      await new Promise<void>((resolve) => {
        if (pc.iceGatheringState === "complete") {
          resolve();
        } else {
          pc.onicegatheringstatechange = () => {
            if (pc.iceGatheringState === "complete") resolve();
          };
          // Timeout after 3s
          setTimeout(resolve, 3000);
        }
      });

      // Send offer to server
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
        if (pc.iceConnectionState === "disconnected" || pc.iceConnectionState === "failed") {
          disconnect();
        }
      };

      setState("active");
    } catch (err) {
      console.error("Voice connection failed:", err);
      setState("error");
      setTimeout(() => setState("idle"), 3000);
    }
  }, [state]);

  const disconnect = useCallback(() => {
    pcRef.current?.close();
    pcRef.current = null;
    streamRef.current?.getTracks().forEach((t) => t.stop());
    streamRef.current = null;
    setState("idle");
  }, []);

  const label = {
    idle: "🎙",
    connecting: "…",
    active: "🔴",
    error: "✗",
  }[state];

  const title = {
    idle: "Start voice assistant",
    connecting: "Connecting...",
    active: "Voice active — click to stop",
    error: "Connection failed",
  }[state];

  return (
    <button
      className={`voice-btn voice-btn--${state}`}
      onClick={connect}
      title={title}
    >
      {label}
    </button>
  );
}
