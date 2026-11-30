// The rendered character: a VRM model drawn with three.js and animated in code from the
// presentation state. Loaded only when a 3D character is in use.
import { VRM, VRMExpressionPresetName, VRMHumanBoneName, VRMLoaderPlugin, VRMUtils } from "@pixiv/three-vrm";
import { createVRMAnimationClip, VRMAnimation, VRMAnimationLoaderPlugin } from "@pixiv/three-vrm-animation";
import { useEffect, useRef } from "react";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";

export interface VrmOptions {
  /** "upper" frames head to waist, "full" the whole body. */
  framing: "upper" | "full";
  /** Whether eyes and head follow the pointer. */
  followCursor: boolean;
  /** Frames per second while visible. */
  fps: number;
  /** Poll the pointer across the whole screen (desktop character only). */
  globalCursor?: () => Promise<{ x: number; y: number } | null>;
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

    let vrm: VRM | null = null;
    let mixer: THREE.AnimationMixer | null = null;
    const clips: Record<string, THREE.AnimationAction> = {};
    let activeClip: THREE.AnimationAction | null = null;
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
      frame();
    };
    const frame = () => {
      // Distance is chosen so the framed span fits the view's height (and width for narrow views).
      const full = live.current.options.framing === "full";
      const span = full ? height * 1.08 : height * 0.5;
      const fov = (camera.fov * Math.PI) / 180;
      let distance = span / 2 / Math.tan(fov / 2);
      const width = full ? height * 0.62 : height * 0.42;
      distance = Math.max(distance, width / 2 / Math.tan(fov / 2) / Math.max(camera.aspect, 0.1));
      // Whatever the view ends up showing, the top of the head sits just under its top edge.
      const visible = 2 * distance * Math.tan(fov / 2);
      const centerY = full ? height * 0.5 : height + 0.05 - visible / 2;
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
        if (head) headY = head.getWorldPosition(new THREE.Vector3()).y;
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
    let time = 0;
    const armDown = { value: 1.45 };

    function play(name: Gesture) {
      if (name === "wave" && clips.wave) {
        clips.wave.reset().setLoop(THREE.LoopOnce, 1).play();
        return;
      }
      gesture = { name, t: 0 };
    }
    live.current.gestures?.(play);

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
        if (document.hidden || !live.current.options.followCursor) return;
        const p = await live.current.options.globalCursor!().catch(() => null);
        if (p) {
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
        const spine = bone("spine");
        const chest = bone("chest");
        const neck = bone("neck");
        const head = bone("head");
        const hips = bone("hips");
        if (spine)
          spine.rotation.set(0.012 * breath + (mode === "listening" ? 0.05 : 0), sway * 0.012, sway * 0.01);
        if (chest) chest.rotation.set(0.015 * breath, 0, 0);
        const nod =
          gesture?.name === "nod" ? Math.sin(gesture.t * 9) * 0.16 * Math.max(0, 1 - gesture.t / 1.2) : 0;
        const tilt = mode === "thinking" ? 0.13 : mode === "listening" ? -0.08 : 0;
        if (neck) neck.rotation.set(-look.pitch * 0.25, look.yaw * 0.3, 0);
        if (head)
          head.rotation.set(
            -look.pitch * 0.45 + nod + talk * Math.sin(time * 5.3) * 0.02,
            look.yaw * 0.5,
            tilt + talk * Math.sin(time * 2.1) * 0.02,
          );
        const hop = gesture?.name === "hop" ? Math.sin(Math.min(1, gesture.t / 0.4) * Math.PI) * 0.035 : 0;
        if (hips) hips.position.y = (hips.userData.restY ??= hips.position.y) + hop + breath * 0.002;

        // Arms: relaxed at the sides, with small state-dependent poses.
        const lu = bone("leftUpperArm");
        const ll = bone("leftLowerArm");
        const ru = bone("rightUpperArm");
        const rl = bone("rightLowerArm");
        const rh = bone("rightHand");
        const waving =
          gesture?.name === "wave"
            ? Math.sin(Math.min(1, gesture.t / 0.35) * (Math.PI / 2)) *
              (gesture.t > 1.7 ? Math.max(0, 1 - (gesture.t - 1.7) / 0.4) : 1)
            : 0;
        const think = mode === "thinking" ? 1 : 0;
        const d = armDown.value;
        if (lu) lu.rotation.set(0, 0, -d + 0.02 * breath + talk * 0.05 * Math.sin(time * 2.3));
        if (ll) ll.rotation.set(0, -0.12 - talk * 0.25 * (0.5 + 0.5 * Math.sin(time * 2.9)), 0);
        // Right arm: down at rest, raised to wave, bent toward the chin while thinking.
        const ruZ = d - waving * (d + 0.9) - think * 0.25;
        if (ru) ru.rotation.set(think * -0.5, 0, ruZ + 0.02 * breath);
        if (rl)
          rl.rotation.set(
            0,
            0.12 + think * 1.9 + talk * 0.2 * (0.5 + 0.5 * Math.sin(time * 2.5 + 1)),
            waving * (0.5 + Math.sin(gesture ? gesture.t * 11 : 0) * 0.45),
          );
        if (rh) rh.rotation.set(0, 0, waving * 0.2);
      }
      if (gesture) {
        gesture.t += dt;
        if (gesture.t > (gesture.name === "wave" ? 2.2 : 1.3)) gesture = null;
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
      // A character that is only idling, with nothing to follow, is drawn at a low rate.
      const resting =
        live.current.presentation.mode === "idle" && !gesture && performance.now() - pointerAt > 1500;
      const step =
        1 / (resting ? Math.min(12, live.current.options.fps) : Math.max(10, live.current.options.fps));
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
