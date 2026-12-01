// The character's visual, driven only by the presentation state. One component for the
// desktop surface, the Character destination and the Character Setup preview.
import { convertFileSrc } from "@tauri-apps/api/core";
import { lazy, Suspense, useEffect, useId, useMemo, useRef, useState } from "react";
import type { OrbMotion } from "./orb";
import type { Gesture } from "./gestures";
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
  /** Being carried, sitting and where the seat is: see `VrmOptions`. A 3D character only. */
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
    const fallback = <BuiltinAvatar presentation={presentation} />;
    // The model and its renderer exist only while this avatar can actually be seen.
    if (props.options?.active === false) return <div className="avatar-vrm" />;
    return (
      <WhenVisible>
        <Suspense fallback={fallback}>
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
  return <BuiltinAvatar presentation={presentation} />;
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

const mouths: Record<string, string> = {
  neutral: "M88 150 Q100 156 112 150",
  happy: "M84 147 Q100 164 116 147",
  sad: "M88 155 Q100 147 112 155",
  angry: "M88 153 Q100 148 112 153",
  relaxed: "M86 149 Q100 159 114 149",
  surprised: "M100 146 a6 7 0 1 0 0.01 0",
};

/** The built-in character: an original, neutral placeholder drawn for this application. */
export function BuiltinAvatar({ presentation }: { presentation: Presentation }) {
  const { mode, expression } = presentation;
  const uid = useId().replace(/:/g, "");
  const closedEyes = expression === "happy" || expression === "relaxed";
  const browTilt = expression === "angry" ? 9 : expression === "sad" ? -8 : 0;
  const eyeRy = expression === "surprised" ? 11 : 9;
  return (
    <svg
      className={`avatar-builtin mode-${mode} expr-${expression}`}
      viewBox="0 0 200 260"
      role="img"
      aria-label={`Character, ${mode}, ${expression}`}
    >
      <defs>
        <linearGradient id={`${uid}-hair`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#2f6f5a" />
          <stop offset="1" stopColor="#1c4a3c" />
        </linearGradient>
        <linearGradient id={`${uid}-coat`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#e9f3ee" />
          <stop offset="1" stopColor="#c3d6cc" />
        </linearGradient>
      </defs>
      <g className="av-float">
        {/* hair behind */}
        <path
          d="M38 118 C30 40 170 40 162 118 C168 170 156 205 146 222 L54 222 C44 205 32 170 38 118Z"
          fill={`url(#${uid}-hair)`}
        />
        {/* body */}
        <path d="M58 258 C58 208 78 192 100 192 C122 192 142 208 142 258Z" fill={`url(#${uid}-coat)`} />
        <path
          d="M88 194 L100 214 L112 194"
          fill="none"
          stroke="#5fe0a8"
          strokeWidth="5"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        {/* neck and head */}
        <rect x="90" y="172" width="20" height="26" rx="8" fill="#f1d3bf" />
        <g className="av-head">
          <ellipse cx="100" cy="122" rx="54" ry="58" fill="#f8dfcd" />
          {/* fringe */}
          <path
            d="M46 116 C44 62 96 52 104 78 C112 52 158 64 154 116 C146 96 132 86 118 84 C112 96 96 100 82 88 C68 90 54 98 46 116Z"
            fill={`url(#${uid}-hair)`}
          />
          {/* brows */}
          <g stroke="#1c4a3c" strokeWidth="3.5" strokeLinecap="round">
            <line x1="66" y1="101" x2="84" y2="101" transform={`rotate(${browTilt} 75 101)`} />
            <line x1="116" y1="101" x2="134" y2="101" transform={`rotate(${-browTilt} 125 101)`} />
          </g>
          {/* eyes */}
          {closedEyes ? (
            <g fill="none" stroke="#1d2b25" strokeWidth="4" strokeLinecap="round">
              <path d="M66 122 Q75 112 84 122" />
              <path d="M116 122 Q125 112 134 122" />
            </g>
          ) : (
            <g className="av-eyes">
              <ellipse cx="75" cy="121" rx="7.5" ry={eyeRy} fill="#1d2b25" />
              <ellipse cx="125" cy="121" rx="7.5" ry={eyeRy} fill="#1d2b25" />
              <circle cx="78" cy="117" r="2.6" fill="#fff" />
              <circle cx="128" cy="117" r="2.6" fill="#fff" />
            </g>
          )}
          {/* cheeks */}
          <g className="av-blush" fill="#f29c8f">
            <ellipse cx="62" cy="140" rx="9" ry="5" />
            <ellipse cx="138" cy="140" rx="9" ry="5" />
          </g>
          {/* mouth */}
          {mode === "speaking" ? (
            <ellipse className="av-talk" cx="100" cy="152" rx="8" ry="6" fill="#8a3b3b" />
          ) : (
            <path
              d={mouths[expression] ?? mouths.neutral}
              fill={expression === "surprised" ? "#8a3b3b" : "none"}
              stroke="#8a3b3b"
              strokeWidth="3.5"
              strokeLinecap="round"
            />
          )}
        </g>
        {mode === "thinking" && (
          <g className="av-dots" fill="#5fe0a8">
            <circle cx="150" cy="52" r="5" />
            <circle cx="166" cy="40" r="6" />
            <circle cx="184" cy="26" r="7" />
          </g>
        )}
        {mode === "listening" && (
          <g className="av-listen" fill="none" stroke="#5fe0a8" strokeWidth="4" strokeLinecap="round">
            <path d="M166 104 Q176 122 166 140" />
            <path d="M178 94 Q194 122 178 150" />
          </g>
        )}
      </g>
    </svg>
  );
}
