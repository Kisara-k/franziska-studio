// The character's visual, driven only by the presentation state. One component for the
// desktop surface, the Character destination and the Character Setup preview. What the
// character does is worked out apart from how it is drawn: a 3D model (VrmAvatar, from
// behavior/performer) or the built-in 2D character, a sheet of drawn frames (SpriteAvatar,
// from sprite/director).
import { convertFileSrc } from "@tauri-apps/api/core";
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import type { Gesture } from "./gestures";
import type { OrbMotion } from "./orb";
import { furina } from "./sprite/furina";
import SpriteAvatar from "./SpriteAvatar";
import type { VrmOptions } from "./VrmAvatar";
import "./avatar.css";

// The 3D renderer is a separate chunk: it is loaded only when a model is in use.
const VrmAvatar = lazy(() => import("./VrmAvatar"));
const OrbAvatar = lazy(() => import("./OrbAvatar"));

export interface Presentation {
  mode: "idle" | "listening" | "thinking" | "speaking";
  expression: "neutral" | "happy" | "sad" | "surprised" | "angry" | "relaxed";
}

export interface CharacterPack {
  id: string;
  name: string;
  kind: "builtin" | "images" | "model";
  images?: Record<string, string>;
  model?: string | null;
  animations?: Record<string, string>;
}

export interface AvatarOptions {
  framing?: "upper" | "full";
  followCursor?: boolean;
  fps?: number;
  globalCursor?: VrmOptions["globalCursor"];
  /** False while the surface showing this avatar is hidden: the renderer is released. */
  active?: boolean;
  gestures?: (play: (g: Gesture) => void) => void;
  /** The orb: beside the character ("with"), in its place ("only") or not at all. */
  orb?: "off" | "with" | "only";
  orbIntensity?: number;
  orbMotion?: OrbMotion;
  hitTest?: VrmOptions["hitTest"];
  /** Being carried, sitting and where the seat is: see `VrmOptions`. Images have neither. */
  carried?: VrmOptions["carried"];
  sitting?: boolean;
  seat?: VrmOptions["seat"];
}

export function Avatar(props: {
  pack: CharacterPack;
  presentation: Presentation;
  options?: AvatarOptions;
  onProblem?: (m: string) => void;
}) {
  const orb = props.options?.orb ?? "off";
  const orbView = (
    <WhenVisible>
      <Suspense fallback={null}>
        <OrbAvatar
          presentation={props.presentation}
          intensity={props.options?.orbIntensity ?? 1}
          motion={props.options?.orbMotion}
          fps={props.options?.fps ?? 30}
        />
      </Suspense>
    </WhenVisible>
  );
  // The orb as the whole presence: no character is loaded at all.
  if (orb === "only") return props.options?.active === false ? <div className="avatar-vrm" /> : orbView;
  const figure = <Figure {...props} />;
  // A 3D character draws the orb in its own scene; the others get it stacked above them.
  if (orb === "with" && !(props.pack.kind === "model" && props.pack.model)) {
    return (
      <div className="avatar-stack">
        <div className="avatar-stack-orb">{props.options?.active === false ? null : orbView}</div>
        <div className="avatar-stack-figure">{figure}</div>
      </div>
    );
  }
  return figure;
}

function Figure(props: {
  pack: CharacterPack;
  presentation: Presentation;
  options?: AvatarOptions;
  onProblem?: (m: string) => void;
}) {
  const { pack, presentation } = props;
  const [broken, setBroken] = useState<string | null>(null);
  useEffect(() => setBroken(null), [pack.id, pack.model]);
  const fail = (message: string) => {
    setBroken(pack.id);
    props.onProblem?.(message);
  };
  const animations = useMemo(
    () => Object.fromEntries(Object.entries(pack.animations ?? {}).map(([k, v]) => [k, convertFileSrc(v)])),
    [pack.animations],
  );
  if (pack.kind === "model" && pack.model && broken !== pack.id) {
    // The model and its renderer exist only while this avatar can actually be seen.
    if (props.options?.active === false) return <div className="avatar-vrm" />;
    return (
      <WhenVisible>
        <Suspense fallback={null}>
          <VrmAvatar
            modelUrl={convertFileSrc(pack.model)}
            animations={animations}
            presentation={presentation}
            options={{
              framing: props.options?.framing ?? "upper",
              followCursor: props.options?.followCursor ?? true,
              fps: props.options?.fps ?? 30,
              globalCursor: props.options?.globalCursor,
              orb: props.options?.orb === "with",
              orbIntensity: props.options?.orbIntensity,
              orbMotion: props.options?.orbMotion,
              hitTest: props.options?.hitTest,
              carried: props.options?.carried,
              sitting: props.options?.sitting,
              seat: props.options?.seat,
            }}
            gestures={props.options?.gestures}
            onProblem={fail}
          />
        </Suspense>
      </WhenVisible>
    );
  }
  if (pack.kind === "images" && pack.images && broken !== pack.id) {
    // One image per state, falling back to the expression, then to idle.
    const file = pack.images[presentation.mode] ?? pack.images[presentation.expression] ?? pack.images.idle;
    if (file) {
      return (
        <img
          className={`avatar-image mode-${presentation.mode}`}
          src={convertFileSrc(file)}
          alt=""
          draggable={false}
          onError={() => fail("The character image could not be loaded. The built-in character is shown.")}
        />
      );
    }
  }
  // The built-in character, also shown when a chosen one cannot be.
  if (props.options?.active === false) return <div className="avatar-vrm" />;
  return (
    <SpriteAvatar
      set={furina}
      presentation={presentation}
      options={{
        followCursor: props.options?.followCursor,
        globalCursor: props.options?.globalCursor,
        hitTest: props.options?.hitTest,
        carried: props.options?.carried,
        seat: props.options?.seat,
      }}
      gestures={props.options?.gestures}
    />
  );
}

/** Mounts its children only while the element is laid out and on screen. */
function WhenVisible(props: { children: React.ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const observer = new IntersectionObserver((entries) => setVisible(entries.some((e) => e.isIntersecting)));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return (
    <div ref={ref} className="avatar-vrm">
      {visible && props.children}
    </div>
  );
}
