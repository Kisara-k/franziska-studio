// Voice entry in the composer: speak instead of typing, and stop the spoken reply.
import { nav, useNav } from "../app/nav";
import { MicButton, StopSpeakingButton, useVoice } from "../design/VoiceControls";
import { Notice } from "../design/ui";

export function ComposerExtras(props: { disabled: boolean }) {
  const threadId = (useNav().views.P03?.item as string | null | undefined) ?? null;
  return (
    <>
      <StopSpeakingButton className="btn quiet icon" />
      <MicButton threadId={threadId} disabled={props.disabled} onUnavailable={() => nav.openConfig("C04")} />
    </>
  );
}

/** Voice problems, shown above the composer; text entry keeps working. */
export function VoiceNotice() {
  const voice = useVoice();
  if (voice.status?.listening) {
    return <Notice tone="ok">Listening... it sends when you stop talking.</Notice>;
  }
  if (!voice.error) return null;
  return (
    <Notice
      tone="warning"
      action={
        <button className="btn small" onClick={() => nav.openConfig("C04")}>
          Open Voice
        </button>
      }
    >
      Voice: {voice.error} You can keep typing.
    </Notice>
  );
}
