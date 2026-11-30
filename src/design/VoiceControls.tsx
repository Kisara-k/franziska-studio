// Microphone and speech controls shared by the composer, the desktop character and the
// quick surfaces. They act on the core's one voice state.
import { Mic, MicOff, Square, VolumeX } from "lucide-react";
import { useState } from "react";
import { errorText, op, useEvent } from "../core/api";
import { useSetting, useVoiceStatus, type VoiceSetting } from "../core/state";

export function useVoice() {
  const status = useVoiceStatus().data;
  const [setting] = useSetting<VoiceSetting>("voice");
  const [level, setLevel] = useState(0);
  const [error, setError] = useState<string | null>(null);
  useEvent("voice.level", (p: { level: number }) => setLevel(p.level));
  useEvent("voice.error", (p: { message: string }) => setError(p.message));
  useEvent("voice.transcript", () => setError(null));
  const inputReady = !!status?.stt_installed && !!setting?.input_enabled;
  return {
    status,
    setting,
    level,
    error,
    inputReady,
    async toggleListening(threadId?: string | null) {
      setError(null);
      try {
        if (status?.listening) await op("voice.listen_stop", {});
        else await op("voice.listen_start", { thread_id: threadId ?? null });
      } catch (e) {
        setError(errorText(e));
      }
    },
    stopSpeaking: () => op("voice.stop_speaking").catch(() => {}),
  };
}

/** Microphone button: start listening, or stop and send what was said. */
export function MicButton(props: {
  threadId?: string | null;
  disabled?: boolean;
  onUnavailable?: () => void;
  className?: string;
}) {
  const voice = useVoice();
  const listening = !!voice.status?.listening;
  if (!voice.status) return null;
  if (!voice.inputReady) {
    return (
      <button
        type="button"
        className={props.className ?? "btn quiet icon"}
        aria-label="Voice input is unavailable. Open Voice settings."
        title="Voice input is unavailable. Open Voice settings."
        onClick={props.onUnavailable}
      >
        <MicOff aria-hidden />
      </button>
    );
  }
  return (
    <button
      type="button"
      className={props.className ?? `btn icon ${listening ? "primary" : "quiet"}`}
      data-active={listening}
      aria-pressed={listening}
      aria-label={listening ? "Stop listening and send" : "Speak"}
      title={listening ? "Listening. Click to send now." : "Speak"}
      disabled={props.disabled && !listening}
      onClick={() => voice.toggleListening(props.threadId)}
      style={
        listening
          ? { boxShadow: `0 0 0 ${Math.min(6, Math.round(voice.level * 60))}px var(--accent-quiet)` }
          : undefined
      }
    >
      {listening ? <Square aria-hidden /> : <Mic aria-hidden />}
    </button>
  );
}

/** Shown only while speech is playing: stops that speech and nothing else. */
export function StopSpeakingButton(props: { className?: string; label?: boolean }) {
  const voice = useVoice();
  if (!voice.status?.speaking) return null;
  return (
    <button
      type="button"
      className={props.className ?? "btn"}
      aria-label="Stop speaking"
      title="Stop the speech. The reply text and everything else continue."
      onClick={voice.stopSpeaking}
    >
      <VolumeX aria-hidden />
      {props.label && "Stop speaking"}
    </button>
  );
}
