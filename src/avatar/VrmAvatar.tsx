// The rendered character: a VRM model drawn with three.js. What it does comes from the
// performer (behavior/), which bones take it from the rig (vrm/rig); this file owns the
// scene, the loading, the inputs and the frame loop. Loaded only when a 3D character is in use.
import { VRM, VRMHumanBoneName, VRMLoaderPlugin, VRMUtils } from "@pixiv/three-vrm";
import { createVRMAnimationClip, VRMAnimation, VRMAnimationLoaderPlugin } from "@pixiv/three-vrm-animation";
import { useEffect, useRef } from "react";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";
import { createPerformer, type Performance } from "./behavior/performer";
import type { Gesture } from "./gestures";
import { animationsOff } from "../core/appearance";
import { createOrb, motionAmount, type OrbMotion } from "./orb";
import { createHitTest } from "./vrm/hit";
import { createRig, type Rig } from "./vrm/rig";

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
   * Receives a test for whether a point of the window (CSS pixels) is on the character or
   * the orb. The desktop window uses it to let clicks elsewhere pass through.
   */
  hitTest?: (test: ((clientX: number, clientY: number) => boolean) | null) => void;
  /** Asked every frame whether the character is being carried, and how fast (pixels per second). */
  carried?: () => { held: boolean; vx: number };
  /** The character sits on an edge instead of standing. */
  sitting?: boolean;
  /**
   * Receives a function telling where the character's seat is: the height of the surface
   * it would sit on and of the top of its head, as fractions of the view's height from the top.
   */
  seat?: (where: (() => { seat: number; head: number } | null) | null) => void;
}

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

/** Frames per second while nothing moves but breathing and the slow sway. */
const REST_RATE = 20;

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
    let rig: Rig | null = null;
    let mixer: THREE.AnimationMixer | null = null;
    const clips: Record<string, THREE.AnimationAction> = {};
    let activeClip: THREE.AnimationAction | null = null;
    let oneShot: THREE.AnimationAction | null = null;
    let headX = 0;
    let headY = 1.4;
    let height = 1.6;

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
        if (loaded.lookAt) loaded.lookAt.target = lookTarget;
        loaded.scene.updateMatrixWorld(true);
        const head = loaded.humanoid.getNormalizedBoneNode("head");
        if (head) ({ x: headX, y: headY } = head.getWorldPosition(new THREE.Vector3()));
        const box = new THREE.Box3().setFromObject(loaded.scene);
        height = Math.max(box.max.y, headY + 0.12);
        rig = createRig(loaded, height);
        lookTarget.position.set(0, headY, 2);
        frame();
        const onFigure = createHitTest(loaded, camera, () =>
          live.current.options.orb ? [[orb.group.position, orb.extent * 0.75]] : [],
        );
        live.current.options.hitTest?.((clientX, clientY) => {
          const rect = el.getBoundingClientRect();
          return onFigure(
            ((clientX - rect.left) / rect.width) * 2 - 1,
            -(((clientY - rect.top) / rect.height) * 2 - 1),
          );
        });
        // User-supplied animations replace the built-in motion of the state they are named for.
        mixer = new THREE.AnimationMixer(loaded.scene);
        mixer.addEventListener("finished", (e) => {
          if (e.action !== oneShot) return;
          oneShot = null;
          e.action.stop();
        });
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

    // ---- what the performance is worked out from ----
    const performer = createPerformer();
    let performance_: Performance | null = null;
    const pointer = { x: 0, y: 0, active: false };
    let pointerAt = 0;
    let voiceLevel = 0;
    let voiceAt = 0;
    let frames = 0;
    // Development only: a state, a seat or a carry set from a script instead of the application.
    const forced: {
      presentation?: Partial<Presentation>;
      sitting?: boolean;
      carried?: { held: boolean; vx: number };
    } = {};

    function play(name: Gesture) {
      // The orb answers a greeting or a hop with a quick spin.
      if (name === "wave" || name === "hop") orb.nudge();
      if (name === "wave" && clips.wave) {
        oneShot = clips.wave.reset().setLoop(THREE.LoopOnce, 1).fadeIn(0.25).play();
        return;
      }
      performer.play(name);
    }
    live.current.gestures?.(play);
    live.current.options.seat?.(() => {
      const hips = vrm?.humanoid.getRawBoneNode("hips");
      if (!hips) return null;
      // The surface is a little under the hip joint.
      const at = hips.getWorldPosition(new THREE.Vector3());
      at.y -= height * 0.05;
      const fromTop = (point: THREE.Vector3) => (1 - point.project(camera).y) / 2;
      return { seat: fromTop(at), head: fromTop(new THREE.Vector3(0, height, 0)) };
    });
    // Development builds expose the performance for scripts/devtools.mjs: play a gesture, set
    // a state, and read where the right arm points and which way its palm faces, in view
    // space (z toward the viewer).
    if (import.meta.env.DEV) {
      const along = (name: VRMHumanBoneName, local: THREE.Vector3) => {
        const node = rig?.bone(name);
        if (!node) return null;
        const v = local.clone().applyQuaternion(node.getWorldQuaternion(new THREE.Quaternion()));
        return [v.x, v.y, v.z].map((n) => Math.round(n * 100) / 100);
      };
      const round = (n: number) => Math.round(n * 1000) / 1000;
      (window as unknown as Record<string, unknown>).__avatar = {
        play,
        /** Overrides the state, the seat or the carry; null gives each back to the application. */
        set: (presentation: Partial<Presentation> | null) =>
          (forced.presentation = presentation ?? undefined),
        sit: (sitting: boolean | null) => (forced.sitting = sitting ?? undefined),
        carry: (carried: { held: boolean; vx: number } | null) => (forced.carried = carried ?? undefined),
        /** The numbers behind the current frame. */
        state: () => {
          const p = performance_;
          if (!p) return null;
          return {
            frames,
            busy: p.busy,
            playing: p.playing,
            lid: round(p.lid),
            eye: [round(p.gaze.eyeYaw), round(p.gaze.eyePitch)],
            head: [round(p.gaze.headYaw), round(p.gaze.headPitch)],
            face: Object.fromEntries(Object.entries(p.face).map(([k, v]) => [k, round(v)])),
            mouth: round(p.mouth.open),
            states: [round(p.posture.listening), round(p.posture.thinking), round(p.posture.speaking)],
            sit: round(p.sit),
            held: [round(p.held.weight), round(p.held.swing)],
          };
        },
        pose: () => {
          const mirror = rig?.mirror ?? 1;
          return {
            gesture: performance_?.playing ?? null,
            // The rig points the right arm along -x at rest (+x for a VRM 0.x model's own frame,
            // which is turned to face the viewer), and its palms face down.
            upperArm: along("rightUpperArm", new THREE.Vector3(-mirror, 0, 0)),
            lowerArm: along("rightLowerArm", new THREE.Vector3(-mirror, 0, 0)),
            palm: along("rightHand", new THREE.Vector3(0, -1, 0)),
            feet: (["leftFoot", "rightFoot"] as const).map(
              (name) =>
                Math.round((rig?.bone(name)?.getWorldPosition(new THREE.Vector3()).y ?? 0) * 1000) / 1000,
            ),
            orb: orb.group.position.toArray().map((n) => Math.round(n * 1000) / 1000),
          };
        },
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

    const offTool = onEvent("agent.tool", (p: { phase: string; ok?: boolean }) => {
      if (p.phase === "start") orb.burst();
      else if (p.ok === false) orb.falter();
    });

    const presentation = (): Presentation => ({ ...live.current.presentation, ...forced.presentation });

    function animate(dt: number) {
      if (!vrm || !rig) return;
      const { mode, expression } = presentation();
      const opts = live.current.options;
      const hasAudio = performance.now() - voiceAt < 250;
      const carried = forced.carried ?? opts.carried?.() ?? { held: false, vx: 0 };
      const p = performer.update(dt, {
        mode,
        expression,
        pointer: opts.followCursor && pointer.active ? pointer : null,
        pointerAge: (performance.now() - pointerAt) / 1000,
        voice: hasAudio ? voiceLevel : null,
        held: carried.held,
        vx: carried.vx,
        sitting: forced.sitting ?? !!opts.sitting,
      });
      performance_ = p;
      frames++;

      // A user animation for this state takes over the body; face and eyes stay generated.
      const wanted = clips[mode] ?? clips.idle ?? null;
      if (wanted !== activeClip) {
        if (wanted) wanted.reset().fadeIn(0.4).play();
        activeClip?.fadeOut(0.4);
        activeClip = wanted;
      }
      mixer?.update(dt);
      if (!activeClip && !oneShot) rig.pose(p);
      lookTarget.position.set(Math.tan(p.gaze.eyeYaw) * 2, headY + Math.tan(p.gaze.eyePitch) * 2, 2);
      rig.face(p);
      vrm.update(dt);

      if (opts.orb) {
        const motion = motionAmount(opts.orbMotion, animationsOff());
        // The orb's spring pulls it toward its place above the head as the head moves.
        const head = rig.bone("head");
        const target = orbHome.clone();
        if (head && motion > 0) {
          head.getWorldPosition(headAt);
          target.x += headAt.x - headX;
          target.y += headAt.y - headY;
        }
        if (motion > 0) {
          const stiffness = 55;
          const damping = 6.5;
          const at = orb.group.position;
          orbVelocity.addScaledVector(target.clone().sub(at), stiffness * dt);
          orbVelocity.multiplyScalar(Math.exp(-damping * dt));
          at.addScaledVector(orbVelocity, dt);
          // Never far from home, whatever the frame rate did.
          at.sub(orbHome).clampLength(0, 0.08).add(orbHome);
        } else {
          orb.group.position.copy(orbHome);
          orbVelocity.set(0, 0, 0);
        }
        orb.update(dt, { mode, level: hasAudio ? voiceLevel : 0, intensity: opts.orbIntensity ?? 1, motion });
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
      // A character that only breathes and sways is drawn at a low rate. Anything a low rate
      // would spoil (a blink, a glance, a change of state, a gesture, the mouth, a pointer
      // to follow) is drawn at the full one for as long as it lasts.
      const resting =
        presentation().mode === "idle" && !performance_?.busy && performance.now() - pointerAt > 1500;
      const fps = Math.max(10, live.current.options.fps);
      // The display hands out frames at its own rate: a step a few milliseconds short of
      // one of them would otherwise wait for the next and halve the rate.
      if (acc < 1 / (resting ? Math.min(REST_RATE, fps) : fps) - 0.004) return;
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
      live.current.options.seat?.(null);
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
