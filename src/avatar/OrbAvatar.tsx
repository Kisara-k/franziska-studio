// The orb on its own: the whole presence when no character is shown, and the companion of
// the built-in or image character. With a 3D character the orb is drawn inside that
// character's scene instead (VrmAvatar).
import { useEffect, useRef } from "react";
import * as THREE from "three";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";
import { animationsOff } from "../core/appearance";
import { createOrb, motionAmount, type OrbMotion } from "./orb";

interface Props {
  presentation: Presentation;
  intensity: number;
  motion?: OrbMotion;
  fps: number;
}

/** Wires the orb to what the agent does: speech level, an operation starting or failing. */
export function listenToAgent(orb: { burst(): void; falter(): void }, onLevel: (level: number) => void) {
  const offLevel = onEvent("voice.level", (p: { source: string; level: number }) => {
    if (p.source === "output") onLevel(p.level);
  });
  const offTool = onEvent("agent.tool", (p: { phase: string; ok?: boolean }) => {
    if (p.phase === "start") orb.burst();
    else if (p.ok === false) orb.falter();
  });
  return () => {
    offLevel();
    offTool();
  };
}

export default function OrbAvatar(props: Props) {
  const host = useRef<HTMLDivElement>(null);
  const live = useRef(props);
  live.current = props;

  useEffect(() => {
    const el = host.current!;
    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, powerPreference: "low-power" });
    } catch {
      return;
    }
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setClearColor(0x000000, 0);
    el.appendChild(renderer.domElement);
    renderer.domElement.style.display = "block";
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(26, 1, 0.1, 20);
    const orb = createOrb(0.13);
    scene.add(orb.group);

    const resize = () => {
      const w = el.clientWidth;
      const h = el.clientHeight;
      if (!w || !h) return;
      renderer.setSize(w, h, false);
      renderer.domElement.style.width = "100%";
      renderer.domElement.style.height = "100%";
      camera.aspect = w / h;
      orb.resize(w, h);
      // Far enough that the whole orb fits the smaller side of the view.
      const fov = (camera.fov * Math.PI) / 180;
      const fit = orb.extent / Math.tan(fov / 2) / Math.min(1, camera.aspect);
      camera.position.set(0, 0, fit);
      camera.updateProjectionMatrix();
    };
    const observer = new ResizeObserver(resize);
    observer.observe(el);

    let level = 0;
    let levelAt = 0;
    const off = listenToAgent(orb, (value) => {
      level = value;
      levelAt = performance.now();
    });

    const clock = new THREE.Clock();
    let raf = 0;
    let acc = 0;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(clock.getDelta(), 0.1);
      if (document.hidden || !el.offsetParent) return;
      acc += dt;
      const motion = motionAmount(live.current.motion, animationsOff());
      const resting = live.current.presentation.mode === "idle";
      const rate =
        motion === 0 ? 4 : resting ? Math.min(20, live.current.fps) : Math.max(10, live.current.fps);
      if (acc < 1 / rate) return;
      orb.update(acc, {
        mode: live.current.presentation.mode,
        level: performance.now() - levelAt < 250 ? level : 0,
        intensity: live.current.intensity,
        motion,
      });
      acc = 0;
      renderer.render(scene, camera);
    };
    resize();
    loop();

    return () => {
      cancelAnimationFrame(raf);
      off();
      observer.disconnect();
      orb.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
      renderer.domElement.remove();
    };
  }, []);

  return (
    <div ref={host} className="avatar-orb" role="img" aria-label={`The orb, ${props.presentation.mode}`} />
  );
}
