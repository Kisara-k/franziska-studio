// The built-in character: an original, neutral placeholder drawn for this application as a
// vector image. It is a second renderer of the same performance the 3D character gives
// (behavior/performer): it blinks, looks, speaks, changes expression and bearing through
// the same code, and only decides here which shapes take which value.
import { useEffect, useId, useRef } from "react";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";
import { createPerformer, type Performance, type PerformerInput } from "./behavior/performer";
import { smooth } from "./behavior/smooth";
import type { Gesture } from "./gestures";

interface Props {
  presentation: Presentation;
  /** Whether the eyes follow the pointer while it is over the window. Defaults to true. */
  followCursor?: boolean;
  /** Receives a function that plays a one-off gesture. */
  gestures?: (play: (g: Gesture) => void) => void;
}

const DEG = 180 / Math.PI;
/** Expression weights arrive at 0.75 at most; the drawing uses their share of that. */
const share = (weight: number) => Math.min(1, weight / 0.75);

/** The mouth as a closed shape: a line when shut, a lens that opens downward when speaking. */
function mouthPath(p: Performance): string {
  const happy = share(p.face.happy);
  const sad = share(p.face.sad);
  const angry = share(p.face.angry);
  const relaxed = share(p.face.relaxed);
  const surprised = share(p.face.surprised);
  const open = Math.min(1, p.mouth.open + surprised * 0.45);
  // Half the width, the height of the corners and how far the middle hangs below them.
  const half = (12 + happy * 4 + relaxed * 2) * (1 - surprised * 0.45) * (1 - p.mouth.oh * 0.5);
  const y = 150 - happy * 3 + sad * 5 + angry * 3 - relaxed;
  const curve = 6 + happy * 11 - sad * 14 - angry * 11 + relaxed * 4;
  const upper = y + curve - open * (4 + surprised * 6);
  const lower = y + curve + open * 15;
  const [l, r] = [(100 - half).toFixed(1), (100 + half).toFixed(1)];
  return `M${l} ${y.toFixed(1)} Q100 ${upper.toFixed(1)} ${r} ${y.toFixed(1)} Q100 ${lower.toFixed(1)} ${l} ${y.toFixed(1)}Z`;
}

export function BuiltinAvatar(props: Props) {
  const uid = useId().replace(/:/g, "");
  const { mode, expression } = props.presentation;
  const live = useRef(props);
  live.current = props;
  const root = useRef<SVGSVGElement>(null);

  useEffect(() => {
    const svg = root.current!;
    const part = (name: string) => svg.querySelector<SVGElement>(`.av-${name}`)!;
    const parts = {
      body: part("float"),
      head: part("head"),
      eyes: part("eyes"),
      shut: part("shut"),
      browLeft: part("brow-left"),
      browRight: part("brow-right"),
      blush: part("blush"),
      mouth: part("mouth"),
      dots: part("dots"),
      listen: part("listen"),
    };
    const performer = createPerformer();
    live.current.gestures?.((g) => performer.play(g));
    // Development only: a state set from a script instead of the application, as for the 3D character.
    let forced: Partial<Presentation> | undefined;
    let animated = false;
    const current = (): Presentation => ({ ...live.current.presentation, ...forced });
    if (import.meta.env.DEV)
      (window as unknown as Record<string, unknown>).__avatar = {
        play: (g: Gesture) => performer.play(g),
        set: (presentation: Partial<Presentation> | null) => (forced = presentation ?? undefined),
        /** Moves even where the system asks for reduced motion, to check the motion there. */
        animate: (on: boolean) => (animated = on),
      };
    const pointer = { x: 0, y: 0, active: false, at: 0 };
    let voice = 0;
    let voiceAt = 0;

    const input = (): PerformerInput => ({
      mode: current().mode,
      expression: current().expression,
      pointer: (live.current.followCursor ?? true) && pointer.active ? pointer : null,
      pointerAge: (performance.now() - pointer.at) / 1000,
      voice: performance.now() - voiceAt < 250 ? voice : null,
      held: false,
      vx: 0,
      sitting: false,
    });

    const draw = (p: Performance) => {
      const { posture: po, gesture: g, gaze } = p;
      const happy = share(p.face.happy);
      const relaxed = share(p.face.relaxed);
      const sad = share(p.face.sad);
      const angry = share(p.face.angry);
      const surprised = share(p.face.surprised);
      const breath = Math.sin(po.breath) * po.breathDepth;
      // Body: breathing, a slow sway, and the knees of a hop or a landing.
      const sway = Math.sin(po.swayPhase) * po.sway;
      const rise = -2 - breath * 1.6 - g.lift * 260 + g.crouch * 9 + po.lean * 30 - g.chest * 3;
      parts.body.setAttribute("transform", `translate(${(sway * 1.2).toFixed(2)} ${rise.toFixed(2)})`);
      // Head: turned toward what is looked at, tipped by state and mood, nodding and shaking.
      const tilt =
        (-po.thinking * 0.09 + po.listening * 0.07 + po.headTilt + g.shrug * 0.07 + g.wave.raise * 0.05) *
          DEG +
        Math.sin(p.time * 2.1) * po.speaking * 1.2;
      const turn = gaze.headYaw * 9 + g.shake * 22;
      const dip = (-gaze.headPitch * 0.6 + po.headPitch + g.nod - g.recoil * 0.05) * 26;
      parts.head.setAttribute(
        "transform",
        `translate(${turn.toFixed(2)} ${dip.toFixed(2)}) rotate(${tilt.toFixed(2)} 100 170)`,
      );
      // Eyes: where they look, how far the lids are down, and the arcs of a smiling face.
      const smiling = smooth((happy + relaxed - 0.3) / 0.5);
      const openness =
        Math.max(0.07, (1 - p.lid) * (1 - smiling)) * (1 + surprised * 0.22 - sad * 0.12 - angry * 0.15);
      const lookX = (gaze.eyeYaw - gaze.headYaw * 0.5) * 16;
      const lookY = -(gaze.eyePitch - gaze.headPitch * 0.5) * 22;
      parts.eyes.setAttribute(
        "transform",
        `translate(${lookX.toFixed(2)} ${lookY.toFixed(2)}) translate(0 121) scale(1 ${openness.toFixed(3)}) translate(0 -121)`,
      );
      parts.eyes.style.opacity = (1 - smiling).toFixed(3);
      parts.shut.style.opacity = smiling.toFixed(3);
      const brow = angry * 10 - sad * 9;
      const browLift = -surprised * 5 - g.recoil * 3 + angry * 2;
      parts.browLeft.setAttribute(
        "transform",
        `translate(0 ${browLift.toFixed(2)}) rotate(${brow.toFixed(2)} 75 101)`,
      );
      parts.browRight.setAttribute(
        "transform",
        `translate(0 ${browLift.toFixed(2)}) rotate(${(-brow).toFixed(2)} 125 101)`,
      );
      parts.blush.style.opacity = Math.min(0.8, 0.25 + (happy + relaxed) * 0.5).toFixed(3);
      parts.mouth.setAttribute("d", mouthPath(p));
      parts.dots.style.opacity = po.thinking.toFixed(3);
      parts.listen.style.opacity = po.listening.toFixed(3);
    };

    // Without motion the character still shows its state: it is drawn settled, once per change.
    const still = window.matchMedia("(prefers-reduced-motion: reduce)");
    let raf = 0;
    let last = performance.now();
    let acc = 0;
    let busy = true;
    let shown = "";
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      const dt = Math.min((now - last) / 1000, 0.1);
      last = now;
      if (document.hidden || !svg.getBoundingClientRect().width) return;
      if (still.matches && !animated) {
        const state = `${current().mode} ${current().expression}`;
        if (state === shown) return;
        shown = state;
        let settled = performer.update(0.05, input());
        for (let i = 0; i < 80; i++) settled = performer.update(0.05, input());
        draw({ ...settled, lid: 0 });
        return;
      }
      acc += dt;
      // The same pacing as the 3D character: a low rate while only breathing.
      const resting = current().mode === "idle" && !busy;
      if (acc < 1 / (resting ? 15 : 30) - 0.004) return;
      const p = performer.update(acc, input());
      acc = 0;
      busy = p.busy || now - pointer.at < 1500;
      draw(p);
    };
    raf = requestAnimationFrame(loop);

    const onMove = (e: PointerEvent) => {
      const rect = svg.getBoundingClientRect();
      if (!rect.width) return;
      pointer.x = Math.max(-3, Math.min(3, ((e.clientX - rect.left) / rect.width) * 2 - 1));
      pointer.y = Math.max(-3, Math.min(3, -(((e.clientY - rect.top) / rect.height) * 2 - 0.9)));
      pointer.active = true;
      pointer.at = performance.now();
    };
    const onLeave = () => (pointer.active = false);
    window.addEventListener("pointermove", onMove);
    document.documentElement.addEventListener("pointerleave", onLeave);
    const offLevel = onEvent("voice.level", (p: { source: string; level: number }) => {
      if (p.source === "output") {
        voice = p.level;
        voiceAt = performance.now();
      }
    });
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("pointermove", onMove);
      document.documentElement.removeEventListener("pointerleave", onLeave);
      offLevel();
    };
  }, []);

  return (
    <svg
      ref={root}
      className="avatar-builtin"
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
            <line className="av-brow-left" x1="66" y1="101" x2="84" y2="101" />
            <line className="av-brow-right" x1="116" y1="101" x2="134" y2="101" />
          </g>
          {/* eyes: open, and the arcs of a smile that closes them */}
          <g className="av-eyes">
            <ellipse cx="75" cy="121" rx="7.5" ry="9" fill="#1d2b25" />
            <ellipse cx="125" cy="121" rx="7.5" ry="9" fill="#1d2b25" />
            <circle cx="78" cy="117" r="2.6" fill="#fff" />
            <circle cx="128" cy="117" r="2.6" fill="#fff" />
          </g>
          <g
            className="av-shut"
            fill="none"
            stroke="#1d2b25"
            strokeWidth="4"
            strokeLinecap="round"
            opacity="0"
          >
            <path d="M66 122 Q75 112 84 122" />
            <path d="M116 122 Q125 112 134 122" />
          </g>
          {/* cheeks */}
          <g className="av-blush" fill="#f29c8f" opacity="0.25">
            <ellipse cx="62" cy="140" rx="9" ry="5" />
            <ellipse cx="138" cy="140" rx="9" ry="5" />
          </g>
          <path
            className="av-mouth"
            d="M88 150 Q100 156 112 150 Q100 156 88 150Z"
            fill="#8a3b3b"
            stroke="#8a3b3b"
            strokeWidth="3.5"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </g>
        <g className="av-dots" fill="#5fe0a8" opacity="0">
          <circle cx="150" cy="52" r="5" />
          <circle cx="166" cy="40" r="6" />
          <circle cx="184" cy="26" r="7" />
        </g>
        <g
          className="av-listen"
          fill="none"
          stroke="#5fe0a8"
          strokeWidth="4"
          strokeLinecap="round"
          opacity="0"
        >
          <path d="M166 104 Q176 122 166 140" />
          <path d="M178 94 Q194 122 178 150" />
        </g>
      </g>
    </svg>
  );
}
