// The rendered character: a VRM model drawn with three.js and animated in code from the
// presentation state. Loaded only when a 3D character is in use.
import { VRM, VRMExpressionPresetName, VRMHumanBoneName, VRMLoaderPlugin, VRMUtils } from "@pixiv/three-vrm";
import { createVRMAnimationClip, VRMAnimation, VRMAnimationLoaderPlugin } from "@pixiv/three-vrm-animation";
import { useEffect, useRef } from "react";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";
import { HOP_LENGTH, hopAt, WAVE_ELBOW, WAVE_LENGTH, WAVE_UPPER, wavePose } from "./gestures";
import { createOrb, motionAmount, type OrbMotion } from "./orb";

export interface VrmOptions {
  /** "upper" frames head to waist, "full" the whole body. */
  framing: "upper" | "full";
  /** Whether eyes and head follow the pointer. */
  followCursor: boolean;
  /** Frames per second while visible. */
  fps: number;
  /** Poll the pointer across the whole screen (desktop character only). */
  globalCursor?: () => Promise<{ x: number; y: number } | null>;
  /** Draw the orb above the character's head. */
  orb?: boolean;
  orbIntensity?: number;
  orbMotion?: OrbMotion;
  /**
   * Receives a test for whether a point of the view (-1 to 1 on both axes, y up) is on the
   * character or the orb. The desktop window uses it to let clicks elsewhere pass through.
   */
  hitTest?: (test: ((x: number, y: number) => boolean) | null) => void;
}

export type Gesture = "wave" | "nod" | "hop";

interface Props {
  modelUrl: string;
  /** Optional user animations by state name (idle, thinking, listening, speaking, wave). */
  animations?: Record<string, string>;
  presentation: Presentation;
  options: VrmOptions;
  /** Receives a function that plays a one-off gesture. */
  gestures?: (play: (g: Gesture) => void) => void;
  onProblem: (message: string) => void;
  onReady?: () => void;
}

const EXPRESSIONS: Record<string, VRMExpressionPresetName | null> = {
  neutral: null,
  happy: "happy",
  sad: "sad",
  angry: "angry",
  surprised: "surprised",
  relaxed: "relaxed",
};

const damp = (current: number, target: number, rate: number, dt: number) =>
  current + (target - current) * (1 - Math.exp(-rate * dt));

export default function VrmAvatar(props: Props) {
  const host = useRef<HTMLDivElement>(null);
  const live = useRef(props);
  live.current = props;

  useEffect(() => {
    const el = host.current!;
    let disposed = false;
    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, powerPreference: "low-power" });
    } catch {
      props.onProblem("3D rendering is not available on this computer. The built-in character is shown.");
      return;
    }
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setClearColor(0x000000, 0);
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    el.appendChild(renderer.domElement);
    renderer.domElement.style.display = "block";

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(26, 1, 0.1, 20);
    scene.add(new THREE.AmbientLight(0xffffff, 1.6));
    const key = new THREE.DirectionalLight(0xffffff, 1.9);
    key.position.set(0.6, 1.2, 1.5);
    scene.add(key);
    const lookTarget = new THREE.Object3D();
    scene.add(lookTarget);
    const orb = createOrb(0.13);
    orb.group.visible = false;
    scene.add(orb.group);
    /** Room kept above the head for the orb, in metres. */
    const ORB_ROOM = 0.66;
    // Where the orb rests above the head, and its spring: it follows the head when the
    // character sways or hops, a moment late and with a small overshoot.
    const orbHome = new THREE.Vector3();
    const orbVelocity = new THREE.Vector3();
    const headAt = new THREE.Vector3();

    let vrm: VRM | null = null;
    let mixer: THREE.AnimationMixer | null = null;
    const clips: Record<string, THREE.AnimationAction> = {};
    let activeClip: THREE.AnimationAction | null = null;
    let headX = 0;
    let headY = 1.4;
    let height = 1.6;
    let mirror = 1;

    const resize = () => {
      const w = el.clientWidth;
      const h = el.clientHeight;
      if (!w || !h) return;
      renderer.setSize(w, h, false);
      renderer.domElement.style.width = "100%";
      renderer.domElement.style.height = "100%";
      camera.aspect = w / h;
      orb.resize(w, h);
      frame();
    };
    const frame = () => {
      // Distance is chosen so the framed span fits the view's height (and width for narrow views).
      const full = live.current.options.framing === "full";
      const withOrb = !!live.current.options.orb;
      // From the feet (or the waist) up to the head, or to the orb above it.
      const top = height + (withOrb ? ORB_ROOM : full ? height * 0.04 : 0.05);
      const bottom = full ? -height * 0.04 : height + 0.05 - height * 0.5;
      const span = top - bottom;
      const fov = (camera.fov * Math.PI) / 180;
      let distance = span / 2 / Math.tan(fov / 2);
      const width = Math.max(full ? height * 0.62 : height * 0.42, withOrb ? orb.extent * 2 : 0);
      distance = Math.max(distance, width / 2 / Math.tan(fov / 2) / Math.max(camera.aspect, 0.1));
      // Whatever the view ends up showing, the top of the head (or the orb) sits just under
      // its top edge; a full-body view is centred so the feet are never cut off.
      const visible = 2 * distance * Math.tan(fov / 2);
      const centerY = full ? (top + bottom) / 2 : top - visible / 2;
      orb.group.visible = withOrb;
      orbHome.set(0, height + ORB_ROOM * 0.52, 0);
      if (!vrm) orb.group.position.copy(orbHome);
      camera.position.set(0, centerY, distance);
      camera.lookAt(0, centerY, 0);
      camera.updateProjectionMatrix();
    };
    const observer = new ResizeObserver(resize);
    observer.observe(el);

    const loader = new GLTFLoader();
    loader.register((parser) => new VRMLoaderPlugin(parser));
    loader.register((parser) => new VRMAnimationLoaderPlugin(parser));

    loader.load(
      props.modelUrl,
      (gltf) => {
        if (disposed) return;
        const loaded = gltf.userData.vrm as VRM | undefined;
        if (!loaded) {
          props.onProblem("The file is not a VRM model. The built-in character is shown.");
          return;
        }
        VRMUtils.removeUnnecessaryVertices(gltf.scene);
        VRMUtils.combineSkeletons(gltf.scene);
        VRMUtils.rotateVRM0(loaded);
        loaded.scene.traverse((o) => (o.frustumCulled = false));
        scene.add(loaded.scene);
        vrm = loaded;
        // A VRM 0.x model is turned to face the viewer, which mirrors its bones' x and z.
        mirror = loaded.meta.metaVersion === "0" ? -1 : 1;
        if (loaded.lookAt) loaded.lookAt.target = lookTarget;
        loaded.scene.updateMatrixWorld(true);
        const head = loaded.humanoid.getNormalizedBoneNode("head");
        if (head) ({ x: headX, y: headY } = head.getWorldPosition(new THREE.Vector3()));
        // The wave turns the forearm and the hand about their length before bending them,
        // which needs the twist applied first.
        for (const name of ["rightLowerArm", "rightHand"] as const)
          loaded.humanoid.getNormalizedBoneNode(name)?.rotation.reorder("ZYX");
        const box = new THREE.Box3().setFromObject(loaded.scene);
        height = Math.max(box.max.y, headY + 0.12);
        lookTarget.position.set(0, headY, 2);
        frame();
        // User-supplied animations replace the built-in motion of the state they are named for.
        mixer = new THREE.AnimationMixer(loaded.scene);
        for (const [name, url] of Object.entries(live.current.animations ?? {})) {
          loader.load(url, (g) => {
            const animation = (g.userData.vrmAnimations as VRMAnimation[] | undefined)?.[0];
            if (!animation || disposed || !vrm || !mixer) return;
            clips[name] = mixer.clipAction(createVRMAnimationClip(animation, vrm));
          });
        }
        live.current.onReady?.();
        play("wave");
      },
      undefined,
      () => {
        if (!disposed)
          props.onProblem("The character model could not be loaded. The built-in character is shown.");
      },
    );

    // ---- state driving the motion ----
    const pointer = { x: 0, y: 0, active: false };
    let pointerAt = 0;
    const look = { yaw: 0, pitch: 0 };
    const weights: Record<string, number> = {};
    let mouth = 0;
    let voiceLevel = 0;
    let voiceAt = 0;
    let blink = 0;
    let nextBlink = 2;
    let gesture: { name: Gesture; t: number } | null = null;
    let hopPose = { crouch: 0, lift: 0, air: 0 };
    let time = 0;
    // Arms hang about 15 degrees out from the body, enough to clear a flared skirt or coat.
    const armDown = { value: 1.31 };

    function play(name: Gesture) {
      // The orb answers a greeting or a hop with a quick spin.
      if (name !== "nod") orb.nudge();
      if (name === "wave" && clips.wave) {
        clips.wave.reset().setLoop(THREE.LoopOnce, 1).play();
        return;
      }
      gesture = { name, t: 0 };
    }
    live.current.gestures?.(play);
    // Development builds expose the pose for scripts/devtools.mjs: play a gesture, and read
    // where the right arm points and which way its palm faces, in view space (z toward the viewer).
    if (import.meta.env.DEV) {
      const along = (name: VRMHumanBoneName, local: THREE.Vector3) => {
        const node = vrm?.humanoid.getNormalizedBoneNode(name);
        if (!node) return null;
        const v = local.clone().applyQuaternion(node.getWorldQuaternion(new THREE.Quaternion()));
        return [v.x, v.y, v.z].map((n) => Math.round(n * 100) / 100);
      };
      (window as unknown as Record<string, unknown>).__avatar = {
        play,
        pose: () => ({
          gesture: gesture && { ...gesture },
          // The rig points the right arm along -x at rest (+x for a VRM 0.x model's own frame,
          // which is turned to face the viewer), and its palms face down.
          upperArm: along("rightUpperArm", new THREE.Vector3(-mirror, 0, 0)),
          lowerArm: along("rightLowerArm", new THREE.Vector3(-mirror, 0, 0)),
          palm: along("rightHand", new THREE.Vector3(0, -1, 0)),
          feet: (["leftFoot", "rightFoot"] as const).map(
            (name) => Math.round((bone(name)?.getWorldPosition(new THREE.Vector3()).y ?? 0) * 1000) / 1000,
          ),
          orb: orb.group.position.toArray().map((n) => Math.round(n * 1000) / 1000),
        }),
      };
    }

    const offLevel = onEvent("voice.level", (p: { source: string; level: number }) => {
      if (p.source === "output") {
        voiceLevel = p.level;
        voiceAt = performance.now();
      }
    });

    const onMove = (e: PointerEvent) => {
      const rect = el.getBoundingClientRect();
      pointer.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -(((e.clientY - rect.top) / rect.height) * 2 - 1);
      pointer.active = true;
      pointerAt = performance.now();
    };
    const onLeave = () => (pointer.active = false);
    const onDown = () => play("hop");
    el.addEventListener("pointermove", onMove);
    el.addEventListener("pointerleave", onLeave);
    el.addEventListener("pointerdown", onDown);

    let cursorTimer: number | undefined;
    if (props.options.globalCursor) {
      cursorTimer = window.setInterval(async () => {
        if (document.hidden) return;
        // Asked even when the character does not follow the pointer: the owner of the
        // window uses the same answer to decide where clicks belong.
        const p = await live.current.options.globalCursor!().catch(() => null);
        if (p && live.current.options.followCursor) {
          const x = Math.max(-3, Math.min(3, p.x));
          const y = Math.max(-3, Math.min(3, p.y));
          if (Math.abs(x - pointer.x) + Math.abs(y - pointer.y) > 0.01) pointerAt = performance.now();
          pointer.x = x;
          pointer.y = y;
          pointer.active = true;
        }
      }, 120);
    }

    const bone = (name: VRMHumanBoneName) => vrm?.humanoid.getNormalizedBoneNode(name) ?? null;
    /** Sets a bone's rotation, written for a model that faces the viewer natively. */
    const turn = (name: VRMHumanBoneName, x: number, y: number, z: number) =>
      bone(name)?.rotation.set(x * mirror, y, z * mirror);

    // Whether a point of the view is on the character: discs around the main joints and
    // the points between them, projected to the view. Cheap, and good enough to decide
    // where a click belongs.
    const JOINTS: [VRMHumanBoneName, number][] = [
      ["head", 0.2],
      ["neck", 0.14],
      ["chest", 0.19],
      ["spine", 0.18],
      ["hips", 0.19],
      ["leftUpperLeg", 0.13],
      ["rightUpperLeg", 0.13],
      ["leftLowerLeg", 0.11],
      ["rightLowerLeg", 0.11],
      ["leftFoot", 0.12],
      ["rightFoot", 0.12],
      ["leftUpperArm", 0.1],
      ["rightUpperArm", 0.1],
      ["leftLowerArm", 0.09],
      ["rightLowerArm", 0.09],
      ["leftHand", 0.1],
      ["rightHand", 0.1],
    ];
    const CHAINS: VRMHumanBoneName[][] = [
      ["hips", "leftUpperLeg", "leftLowerLeg", "leftFoot"],
      ["hips", "rightUpperLeg", "rightLowerLeg", "rightFoot"],
      ["chest", "leftUpperArm", "leftLowerArm", "leftHand"],
      ["chest", "rightUpperArm", "rightLowerArm", "rightHand"],
    ];
    const world = new THREE.Vector3();
    const hit = (x: number, y: number): boolean => {
      if (!vrm) return true;
      const fov = (camera.fov * Math.PI) / 180;
      const near = (point: THREE.Vector3, radius: number) => {
        const depth = camera.position.z - point.z;
        const p = point.clone().project(camera);
        const r = radius / (depth * Math.tan(fov / 2));
        return ((x - p.x) * camera.aspect) ** 2 + (y - p.y) ** 2 <= r * r;
      };
      if (live.current.options.orb && near(orb.group.position, orb.extent * 0.75)) return true;
      const at = (name: VRMHumanBoneName) =>
        vrm!.humanoid.getRawBoneNode(name)?.getWorldPosition(world).clone();
      for (const [name, radius] of JOINTS) {
        const p = at(name);
        if (p && near(p, radius)) return true;
      }
      for (const chain of CHAINS) {
        for (let i = 0; i + 1 < chain.length; i++) {
          const [a, b] = [at(chain[i]), at(chain[i + 1])];
          if (a && b && (near(a.clone().lerp(b, 0.33), 0.12) || near(a.clone().lerp(b, 0.66), 0.12)))
            return true;
        }
      }
      return false;
    };
    live.current.options.hitTest?.(hit);

    const offTool = onEvent("agent.tool", (p: { phase: string; ok?: boolean }) => {
      if (p.phase === "start") orb.burst();
      else if (p.ok === false) orb.falter();
    });

    function animate(dt: number) {
      if (!vrm) return;
      time += dt;
      const { mode, expression } = live.current.presentation;
      const opts = live.current.options;

      // A user animation for this state takes over the body; face and eyes stay procedural.
      const wanted = clips[mode] ?? clips.idle ?? null;
      if (wanted !== activeClip) {
        if (wanted) wanted.reset().fadeIn(0.4).play();
        activeClip?.fadeOut(0.4);
        activeClip = wanted;
      }
      mixer?.update(dt);
      const procedural = !activeClip;

      // Eyes and head follow the pointer, or drift a little on their own.
      const follow = opts.followCursor && pointer.active;
      let yawTarget = follow ? pointer.x * 0.5 : Math.sin(time * 0.31) * 0.06;
      let pitchTarget = follow ? pointer.y * 0.16 : Math.sin(time * 0.23) * 0.03;
      if (mode === "thinking") {
        yawTarget = 0.28;
        pitchTarget = 0.22;
      }
      look.yaw = damp(look.yaw, Math.max(-0.7, Math.min(0.7, yawTarget)), 6, dt);
      look.pitch = damp(look.pitch, Math.max(-0.22, Math.min(0.22, pitchTarget)), 6, dt);
      lookTarget.position.set(Math.tan(look.yaw) * 2, headY + Math.tan(look.pitch) * 2, 2);

      if (procedural) {
        const breath = Math.sin(time * 1.7);
        const sway = Math.sin(time * 0.6);
        const talk = mode === "speaking" ? 1 : 0;
        const hips = bone("hips");
        turn("spine", 0.012 * breath + (mode === "listening" ? 0.05 : 0), sway * 0.012, sway * 0.01);
        turn("chest", 0.015 * breath, 0, 0);
        const nod =
          gesture?.name === "nod" ? Math.sin(gesture.t * 9) * 0.16 * Math.max(0, 1 - gesture.t / 1.2) : 0;
        const tilt = mode === "thinking" ? 0.13 : mode === "listening" ? -0.08 : 0;
        turn("neck", -look.pitch * 0.25, look.yaw * 0.3, 0);
        turn(
          "head",
          -look.pitch * 0.45 + nod + talk * Math.sin(time * 5.3) * 0.02,
          look.yaw * 0.5,
          tilt + talk * Math.sin(time * 2.1) * 0.02,
        );
        // A hop is crouch, spring up with straight legs, land and give: the hips drop by
        // what the bent knees take off the legs, so the feet stay on the floor except in the air.
        hopPose = gesture?.name === "hop" ? hopAt(gesture.t) : { crouch: 0, lift: 0, air: 0 };
        const crouch = hopPose.crouch * 0.5;

        // Lower body: the weight moves slowly from one leg to the other. The hips slide
        // and tip toward the standing leg while both legs lean back the other way, so the
        // feet stay where they are; the free leg's knee softens.
        const shift = Math.sin(time * 0.42) * (mode === "thinking" ? 0.5 : 1);
        const legLength = Math.max(0.3, (hips?.userData.restY ?? height * 0.52) as number);
        const slide = shift * 0.016;
        const lean = Math.atan2(slide, legLength);
        const tip = shift * 0.022;
        const sink = legLength * (1 - Math.cos(crouch / 2));
        if (hips) {
          hips.position.y =
            (hips.userData.restY ??= hips.position.y) +
            hopPose.lift -
            sink +
            breath * 0.002 -
            Math.abs(shift) * 0.003;
          hips.position.x = (hips.userData.restX ??= hips.position.x) + slide * mirror;
          turn("hips", 0, sway * 0.015, tip);
        }
        const soften = (side: number) => Math.max(0, shift * side) * 0.09 + crouch;
        (["left", "right"] as const).forEach((name, i) => {
          const side = i === 0 ? 1 : -1;
          const knee = soften(side);
          turn(`${name}UpperLeg`, -knee * 0.5, 0, lean - tip);
          turn(`${name}LowerLeg`, knee, 0, 0);
          // In the air the toes point down a little.
          turn(`${name}Foot`, -knee * 0.5 + hopPose.air * 0.25, 0, -lean);
        });

        // Arms: relaxed at the sides, with small state-dependent poses.
        const wave = gesture?.name === "wave" ? wavePose(gesture.t) : { raise: 0, swing: 0, flick: 0 };
        const waving = wave.raise;
        const think = mode === "thinking" ? 1 : 0;
        const d = armDown.value - hopPose.air * 0.3;
        turn("leftUpperArm", 0, 0, -d + 0.02 * breath + talk * 0.05 * Math.sin(time * 2.3));
        turn("leftLowerArm", 0, -0.12 - talk * 0.25 * (0.5 + 0.5 * Math.sin(time * 2.9)), 0);
        // Right arm: down at rest, bent toward the chin while thinking. To wave, the upper arm
        // goes out and a little forward to just below the shoulder, the elbow bends so the
        // forearm stands up, forearm and wrist turn the palm to the viewer, and the forearm
        // swings side to side about the elbow with the hand trailing it.
        const ruZ = d + waving * (WAVE_UPPER - d) - think * 0.25 * (1 - waving);
        turn("rightUpperArm", think * -0.5 * (1 - waving), waving * 0.25, ruZ + 0.02 * breath);
        turn(
          "rightLowerArm",
          waving * -0.7,
          (0.12 + think * 1.9 + talk * 0.2 * (0.5 + 0.5 * Math.sin(time * 2.5 + 1))) * (1 - waving),
          waving * (WAVE_ELBOW - WAVE_UPPER) + wave.swing,
        );
        turn("rightHand", waving * -0.85, 0, wave.flick);
        // The head tips toward the raised hand and the chest leans a touch away from it.
        bone("head")?.rotateZ(waving * 0.07 * mirror);
        bone("chest")?.rotateZ(-waving * 0.03 * mirror);
      }
      if (gesture) {
        gesture.t += dt;
        const length = gesture.name === "wave" ? WAVE_LENGTH : gesture.name === "hop" ? HOP_LENGTH : 1.3;
        if (gesture.t > length) gesture = null;
      }

      // Face: expression, blink and mouth.
      const manager = vrm.expressionManager;
      if (manager) {
        for (const [name, preset] of Object.entries(EXPRESSIONS)) {
          if (!preset) continue;
          const target =
            name === expression
              ? gesture?.name === "wave"
                ? 0.5
                : 0.75
              : gesture?.name === "wave" && name === "happy"
                ? 0.6
                : 0;
          weights[preset] = damp(weights[preset] ?? 0, target, 7, dt);
          manager.setValue(preset, weights[preset]);
        }
        nextBlink -= dt;
        if (nextBlink <= 0) {
          blink = 1;
          nextBlink = 2.2 + Math.random() * 3.5;
        }
        blink = Math.max(0, blink - dt * 7);
        const eyesClosedByFace = (weights.happy ?? 0) + (weights.relaxed ?? 0) > 0.4;
        manager.setValue("blink", eyesClosedByFace ? 0 : Math.sin(Math.min(1, blink) * Math.PI));

        // Lips follow the actual speech level when there is audio, a soft flap otherwise.
        const hasAudio = performance.now() - voiceAt < 250;
        let mouthTarget = 0;
        if (hasAudio) mouthTarget = Math.min(1, voiceLevel * 7);
        else if (mode === "speaking")
          mouthTarget = 0.25 + 0.3 * Math.abs(Math.sin(time * 9.5)) * (0.6 + 0.4 * Math.sin(time * 3.1));
        mouth = damp(mouth, mouthTarget, 22, dt);
        manager.setValue("aa", mouth * 0.9);
        manager.setValue("oh", hasAudio ? Math.max(0, 0.3 - mouth) * 0.3 * Math.min(1, voiceLevel * 20) : 0);
      }
      vrm.update(dt);
      if (opts.orb) {
        const motion = motionAmount(opts.orbMotion);
        // The orb's spring pulls it toward its place above the head as the head moves.
        const head = bone("head");
        const target = orbHome.clone();
        if (head && motion > 0) {
          head.getWorldPosition(headAt);
          target.x += headAt.x - headX;
          target.y += headAt.y - headY;
        }
        if (motion > 0) {
          const stiffness = 55;
          const damping = 6.5;
          const p = orb.group.position;
          orbVelocity.addScaledVector(target.clone().sub(p), stiffness * dt);
          orbVelocity.multiplyScalar(Math.exp(-damping * dt));
          p.addScaledVector(orbVelocity, dt);
          // Never far from home, whatever the frame rate did.
          p.sub(orbHome).clampLength(0, 0.08).add(orbHome);
        } else {
          orb.group.position.copy(orbHome);
          orbVelocity.set(0, 0, 0);
        }
        orb.update(dt, {
          mode,
          level: performance.now() - voiceAt < 250 ? voiceLevel : 0,
          intensity: opts.orbIntensity ?? 1,
          motion,
        });
      }
    }

    // Render only while visible, at a capped rate.
    const clock = new THREE.Clock();
    let raf = 0;
    let acc = 0;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(clock.getDelta(), 0.1);
      if (document.hidden || !el.offsetParent) return;
      acc += dt;
      // A character that is only idling, with nothing to follow, is drawn at a low rate;
      // a little higher while the orb above it moves, as the orb alone is drawn.
      const resting =
        live.current.presentation.mode === "idle" && !gesture && performance.now() - pointerAt > 1500;
      const { orb: withOrb, orbMotion } = live.current.options;
      const restRate = withOrb && motionAmount(orbMotion) > 0 ? 20 : 12;
      const step =
        1 / (resting ? Math.min(restRate, live.current.options.fps) : Math.max(10, live.current.options.fps));
      if (acc < step) return;
      frame();
      animate(acc);
      acc = 0;
      renderer.render(scene, camera);
    };
    resize();
    loop();

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      window.clearInterval(cursorTimer);
      offLevel();
      offTool();
      live.current.options.hitTest?.(null);
      orb.dispose();
      observer.disconnect();
      el.removeEventListener("pointermove", onMove);
      el.removeEventListener("pointerleave", onLeave);
      el.removeEventListener("pointerdown", onDown);
      if (vrm) VRMUtils.deepDispose(vrm.scene);
      renderer.dispose();
      renderer.forceContextLoss();
      renderer.domElement.remove();
    };
    // The scene is rebuilt only when the model itself changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.modelUrl]);

  return <div ref={host} className="avatar-vrm" />;
}
