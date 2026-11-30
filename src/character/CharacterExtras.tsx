// Voice on the desktop character: talk to it without opening the window.
import { op } from "../core/api";
import { MicButton, StopSpeakingButton } from "../design/VoiceControls";

export function CharacterExtras() {
  return (
    <>
      <StopSpeakingButton className="" />
      <MicButton
        className=""
        onUnavailable={() => op("shell.open", { workspace: "config", target: "C04" })}
      />
    </>
  );
}
