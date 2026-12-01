// The orb: a small luminous sphere of nodes and links that shows what the agent is doing.
// An original effect drawn in code, with no image or model file. It serves four roles
// through one mapping from state to motion: an ambient presence while idle, an indicator
// of listening, thinking and speaking, a burst when the character acts, and, on its own,
// a lightweight stand-in for the character.
//
// Glow is made with additive sprites, not a bloom pass: a bloom pass would need a second
// render target and loses the window's transparency.
import * as THREE from "three";

export interface OrbState {
  mode: "idle" | "listening" | "thinking" | "speaking";
  /** Loudness of the speech being played, 0 to 1, when there is audio. */
  level: number;
  /** 0.3 to 1.5: how bright the orb is overall. */
  intensity: number;
  /**
   * How much it moves, 0 to 1 (see `motionAmount`). At 0 it is still: no spin, no drift, a
   * steady glow, as when the system asks for less motion.
   */
  motion: number;
}

/** The orb's motion setting: follow the system's reduced-motion setting, or a fixed amount. */
export type OrbMotion = "system" | "lively" | "gentle" | "still";

/** The amount of motion for a setting: 1 lively, about half gentle, 0 still. */
export function motionAmount(setting: OrbMotion | undefined, reduced = prefersReducedMotion()): number {
  switch (setting) {
    case "lively":
      return 1;
    case "gentle":
      return 0.45;
    case "still":
      return 0;
    default:
      return reduced ? 0 : 1;
  }
}

export interface Orb {
  group: THREE.Group;
  /** Radius of everything the orb draws, in the group's units, for framing and hit tests. */
  extent: number;
  update(dt: number, state: OrbState): void;
  /** The character started an operation: a short outward burst. */
  burst(): void;
  /** An operation failed: a brief dim flicker. */
  falter(): void;
  /** The character greeted or hopped: a quick extra spin and a brighter beat. */
  nudge(): void;
  dispose(): void;
}

const NODES = 46;
const MOTES = 16;

function sprite(draw: (ctx: CanvasRenderingContext2D, size: number) => void): THREE.CanvasTexture {
  const size = 64;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  draw(canvas.getContext("2d")!, size);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

const glowTexture = () =>
  sprite((ctx, size) => {
    const g = ctx.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2);
    g.addColorStop(0, "rgba(255,255,255,1)");
    g.addColorStop(0.18, "rgba(255,255,255,0.85)");
    g.addColorStop(0.45, "rgba(255,255,255,0.22)");
    g.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, size, size);
  });

const backingTexture = () =>
  sprite((ctx, size) => {
    const g = ctx.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2);
    g.addColorStop(0, "rgba(6,14,24,0.78)");
    g.addColorStop(0.45, "rgba(6,14,24,0.62)");
    g.addColorStop(0.75, "rgba(6,14,24,0.22)");
    g.addColorStop(1, "rgba(6,14,24,0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, size, size);
  });

const squareTexture = () =>
  sprite((ctx, size) => {
    ctx.fillStyle = "rgba(255,255,255,0.9)";
    ctx.fillRect(size * 0.25, size * 0.25, size * 0.5, size * 0.5);
  });

/** Evenly spread points on a unit sphere. */
function spherePoints(count: number): THREE.Vector3[] {
  const golden = Math.PI * (3 - Math.sqrt(5));
  return Array.from({ length: count }, (_, i) => {
    const y = 1 - (i / (count - 1)) * 2;
    const r = Math.sqrt(1 - y * y);
    return new THREE.Vector3(Math.cos(golden * i) * r, y, Math.sin(golden * i) * r);
  });
}

const damp = (current: number, target: number, rate: number, dt: number) =>
  current + (target - current) * (1 - Math.exp(-rate * dt));

/**
 * Builds the orb with the given radius. `color` tints the glow; the core stays near white.
 * Additive blending on a transparent canvas only shows over what is behind the window when
 * colours are premultiplied, which three.js does by default for a transparent renderer.
 */
export function createOrb(radius: number, color = 0x8fd4ff, warm = 0xff8a6a): Orb {
  const group = new THREE.Group();
  const tint = new THREE.Color(color);
  const warmTint = new THREE.Color(warm);
  const white = new THREE.Color(0xffffff);
  const glow = glowTexture();
  const square = squareTexture();
  const additive = {
    transparent: true,
    blending: THREE.AdditiveBlending,
    depthWrite: false,
    depthTest: false,
  };

  // Nodes on the sphere, each with its own brightness.
  const points = spherePoints(NODES);
  const nodeGeometry = new THREE.BufferGeometry().setFromPoints(
    points.map((p) => p.clone().multiplyScalar(radius)),
  );
  const nodeColors = new Float32Array(NODES * 3);
  nodeGeometry.setAttribute("color", new THREE.BufferAttribute(nodeColors, 3));
  const nodeMaterial = new THREE.PointsMaterial({
    map: glow,
    size: radius * 0.34,
    vertexColors: true,
    sizeAttenuation: true,
    ...additive,
  });
  const nodes = new THREE.Points(nodeGeometry, nodeMaterial);

  // Links from each node to its nearest neighbours.
  const linkPositions: number[] = [];
  points.forEach((p, i) => {
    const nearest = points
      .map((q, j) => ({ j, d: p.distanceToSquared(q) }))
      .filter((n) => n.j !== i)
      .sort((a, b) => a.d - b.d)
      .slice(0, 3);
    for (const n of nearest) {
      if (n.j < i) continue;
      linkPositions.push(p.x * radius, p.y * radius, p.z * radius);
      linkPositions.push(points[n.j].x * radius, points[n.j].y * radius, points[n.j].z * radius);
    }
  });
  const linkGeometry = new THREE.BufferGeometry();
  linkGeometry.setAttribute("position", new THREE.Float32BufferAttribute(linkPositions, 3));
  const linkMaterial = new THREE.LineBasicMaterial({ color: tint, opacity: 0.3, ...additive });
  const links = new THREE.LineSegments(linkGeometry, linkMaterial);

  // A wider faceted shell that turns the other way.
  const shellGeometry = new THREE.EdgesGeometry(new THREE.IcosahedronGeometry(radius * 1.45, 0));
  const shellMaterial = new THREE.LineBasicMaterial({ color: tint, opacity: 0.22, ...additive });
  const shell = new THREE.LineSegments(shellGeometry, shellMaterial);

  // Two orbital rings.
  const ringMaterial = new THREE.LineBasicMaterial({ color: white, opacity: 0.3, ...additive });
  const ringGeometry = new THREE.BufferGeometry().setFromPoints(
    Array.from({ length: 73 }, (_, i) => {
      const a = (i / 72) * Math.PI * 2;
      return new THREE.Vector3(Math.cos(a), 0, Math.sin(a));
    }),
  );
  const rings = [0.5, -0.9].map((tilt, i) => {
    const ring = new THREE.Line(ringGeometry, ringMaterial);
    ring.rotation.set(tilt, 0, i === 0 ? 0.25 : -0.4);
    ring.scale.setScalar(radius * (1.18 + i * 0.16));
    return ring;
  });

  // The glowing core.
  const coreMaterial = new THREE.SpriteMaterial({ map: glow, color: white, ...additive });
  const core = new THREE.Sprite(coreMaterial);
  const haloMaterial = new THREE.SpriteMaterial({ map: glow, color: tint, opacity: 0.5, ...additive });
  const halo = new THREE.Sprite(haloMaterial);

  // A soft dark backing, drawn first and blended normally. Additive light adds nothing to
  // a bright wallpaper; with this behind it the orb reads on any background, and on a dark
  // one the backing itself cannot be seen.
  const backingMaterial = new THREE.SpriteMaterial({
    map: backingTexture(),
    transparent: true,
    depthWrite: false,
    depthTest: false,
  });
  const backing = new THREE.Sprite(backingMaterial);
  backing.scale.setScalar(radius * 4.4);
  backing.renderOrder = -1;

  // Small square motes drifting around it.
  const moteSeeds = Array.from({ length: MOTES }, (_, i) => ({
    angle: (i / MOTES) * Math.PI * 2 + Math.sin(i * 12.9) * 0.6,
    lift: Math.sin(i * 7.3) * 0.9,
    orbit: 1.7 + ((i * 37) % 10) / 12,
    speed: 0.12 + ((i * 53) % 10) / 60,
  }));
  const motePositions = new Float32Array(MOTES * 3);
  const moteColors = new Float32Array(MOTES * 3).fill(1);
  const moteGeometry = new THREE.BufferGeometry();
  moteGeometry.setAttribute("position", new THREE.BufferAttribute(motePositions, 3));
  moteGeometry.setAttribute("color", new THREE.BufferAttribute(moteColors, 3));
  const moteMaterial = new THREE.PointsMaterial({
    map: square,
    color: white,
    vertexColors: true,
    size: radius * 0.2,
    opacity: 0.55,
    sizeAttenuation: true,
    ...additive,
  });
  const motes = new THREE.Points(moteGeometry, moteMaterial);

  // A ripple facing the viewer: drawn inward while listening, sent outward with the voice
  // and with a burst.
  const rippleMaterial = new THREE.LineBasicMaterial({ color: tint, opacity: 0, ...additive });
  const rippleGeometry = new THREE.BufferGeometry().setFromPoints(
    Array.from({ length: 73 }, (_, i) => {
      const a = (i / 72) * Math.PI * 2;
      return new THREE.Vector3(Math.cos(a), Math.sin(a), 0);
    }),
  );
  const ripple = new THREE.Line(rippleGeometry, rippleMaterial);

  const spinning = new THREE.Group();
  spinning.add(nodes, links);
  // Everything but the backing floats together; the backing stays put so the drift reads.
  const body = new THREE.Group();
  body.add(halo, core, spinning, shell, ...rings, motes, ripple);
  group.add(backing, body);
  // A group's render order applies to everything inside it, so the inner group needs the same
  // order, or the backing would be drawn over the glow.
  group.renderOrder = body.renderOrder = 10;
  const ringTilts = rings.map((ring) => ring.rotation.x);

  let time = 0;
  let spin = 0;
  let brightness = 0.5;
  let pulse = 0;
  let ringScale = 1;
  let bursting = 0;
  let faltering = 0;
  let kick = 0;
  let ripplePhase = 0;

  function update(dt: number, state: OrbState) {
    time += dt;
    const { mode } = state;
    const motion = Math.max(0, Math.min(1, state.motion));
    const reduced = motion === 0;
    // Gentle motion is slower as well as smaller, but never so slow it looks stuck.
    const pace = reduced ? 0 : 0.35 + 0.65 * motion;
    const acting = bursting > 0 ? 1 - bursting / 0.9 : -1;

    // What each state asks for.
    const spinTarget =
      pace * (mode === "thinking" ? 1.1 : mode === "speaking" ? 0.4 : mode === "listening" ? 0.12 : 0.28);
    const brightTarget = mode === "idle" ? 0.5 : mode === "listening" ? 0.8 : 0.95;
    const ringTarget = mode === "listening" ? 0.84 : mode === "thinking" ? 1.08 : 1;
    spin = damp(spin, spinTarget, 3, dt);
    // A nudge adds a spin that dies away over a little under a second.
    kick = Math.max(0, kick - dt * 1.3);
    const turning = spin + kick * kick * 2.4 * pace;
    brightness = damp(brightness, brightTarget, 4, dt);
    ringScale = damp(ringScale, ringTarget, 5, dt);

    // It floats: a slow bob, a slight sideways drift and a lean, like something hovering.
    body.position.set(
      Math.sin(time * 0.7) * radius * 0.06 * motion,
      Math.sin(time * 1.15) * radius * 0.14 * motion,
      0,
    );
    body.rotation.z = Math.sin(time * 0.5) * 0.08 * motion;

    // The core beats with the voice while speaking, breathes otherwise.
    const beat =
      mode === "speaking"
        ? state.level > 0.01
          ? Math.min(1, state.level * 6)
          : 0.45 + 0.35 * Math.abs(Math.sin(time * 7.5))
        : mode === "listening"
          ? 0.3 + 0.2 * Math.sin(time * 4.2)
          : 0.12 + 0.1 * Math.sin(time * 1.3);
    pulse = damp(pulse, reduced ? 0.2 : beat + kick * 0.5, 14, dt);

    // An error dims it for a moment and warms the colour.
    const flicker = faltering > 0 ? 0.35 + 0.3 * Math.abs(Math.sin(faltering * 40)) : 1;
    const hue = faltering > 0 ? warmTint : tint;
    const level = brightness * flicker * state.intensity;

    spinning.rotation.y += turning * dt;
    spinning.rotation.x = Math.sin(time * 0.3) * 0.25 * motion;
    shell.rotation.y -= turning * 0.6 * dt;
    shell.rotation.z += turning * 0.25 * dt;
    const swell = acting >= 0 ? 1 + 0.4 * Math.sin(acting * Math.PI) : 1;
    shell.scale.setScalar(swell);
    shellMaterial.opacity = Math.min(1, (0.2 + (acting >= 0 ? 0.5 * (1 - acting) : 0)) * level * 1.6);
    shellMaterial.color.copy(hue);
    rings.forEach((ring, i) => {
      ring.scale.setScalar(radius * (1.18 + i * 0.16) * ringScale * swell);
      if (reduced) return;
      ring.rotation.y += (i === 0 ? 0.5 : -0.35) * (0.4 + turning) * pace * dt;
      // The rings' planes wobble slowly, like orbits that precess.
      ring.rotation.x = ringTilts[i] + Math.sin(time * (0.37 + i * 0.11) + i * 2) * 0.18 * motion;
    });
    ringMaterial.opacity = Math.min(1, 0.32 * level * 1.5);
    linkMaterial.opacity = Math.min(
      1,
      (0.28 + (mode === "thinking" ? 0.18 : 0) + (acting >= 0 ? 0.4 * (1 - acting) : 0)) * level * 1.5,
    );
    linkMaterial.color.copy(hue);

    // Nodes: a soft twinkle, or lit one after another while thinking.
    for (let i = 0; i < NODES; i++) {
      const wave =
        mode === "thinking" && !reduced
          ? 0.35 + 0.65 * Math.max(0, Math.sin(time * 5 * pace - i * 0.55))
          : 0.75 + 0.25 * motion * Math.sin(time * (1.1 + (i % 7) * 0.23) + i * 2.4);
      const c = (i % 5 === 0 ? white : hue).clone().multiplyScalar(Math.min(1.4, wave * level * 1.4));
      nodeColors[i * 3] = c.r;
      nodeColors[i * 3 + 1] = c.g;
      nodeColors[i * 3 + 2] = c.b;
    }
    nodeGeometry.attributes.color.needsUpdate = true;

    core.scale.setScalar(radius * (1.1 + pulse * 0.9));
    coreMaterial.opacity = Math.min(1, 0.55 + pulse * 0.45) * Math.min(1, level * 1.4);
    halo.scale.setScalar(radius * (3.4 + pulse * 1.4) * swell);
    haloMaterial.opacity = Math.min(1, (0.3 + pulse * 0.3) * level);
    haloMaterial.color.copy(hue);

    // Motes drift, and fly outward during a burst.
    const reach = acting >= 0 ? 1 + 0.8 * Math.sin(acting * Math.PI) : 1;
    moteSeeds.forEach((m, i) => {
      m.angle += m.speed * (1 + turning * 1.5) * pace * dt;
      const r = radius * m.orbit * reach;
      motePositions[i * 3] = Math.cos(m.angle) * r;
      motePositions[i * 3 + 1] = (m.lift + Math.sin(time * 0.7 + i) * 0.15 * motion) * radius;
      motePositions[i * 3 + 2] = Math.sin(m.angle) * r * 0.6;
      // Each mote glints on its own rhythm.
      const glint = 1 - 0.55 * motion * (0.5 + 0.5 * Math.sin(time * (1.6 + (i % 5) * 0.37) + i * 1.7));
      moteColors[i * 3] = moteColors[i * 3 + 1] = moteColors[i * 3 + 2] = glint;
    });
    moteGeometry.attributes.position.needsUpdate = true;
    moteGeometry.attributes.color.needsUpdate = true;
    moteMaterial.opacity = Math.min(1, 0.5 * level * 1.4);

    // The ripple: inward while listening, outward with the voice or a burst, none otherwise.
    const outward = acting >= 0 || mode === "speaking";
    const rippling = !reduced && (acting >= 0 || mode === "speaking" || mode === "listening");
    ripplePhase =
      (ripplePhase + dt * (acting >= 0 ? 1.6 : mode === "speaking" ? 0.9 + pulse : 0.7) * pace) % 1;
    const p = outward ? ripplePhase : 1 - ripplePhase;
    ripple.scale.setScalar(radius * (1 + 1.5 * p));
    const strength = acting >= 0 ? 1 : mode === "speaking" ? 0.35 + 0.65 * pulse : 0.7;
    rippleMaterial.opacity = rippling
      ? Math.min(1, (outward ? 1 - p : p * (1 - p) * 4) * 0.45 * strength * level * motion)
      : damp(rippleMaterial.opacity, 0, 8, dt);
    rippleMaterial.color.copy(hue);

    bursting = Math.max(0, bursting - dt);
    faltering = Math.max(0, faltering - dt);
  }

  return {
    group,
    extent: radius * 2.9,
    update,
    burst: () => (bursting = 0.9),
    falter: () => (faltering = 0.6),
    nudge: () => (kick = 1),
    dispose() {
      for (const geometry of [
        nodeGeometry,
        linkGeometry,
        shellGeometry,
        ringGeometry,
        moteGeometry,
        rippleGeometry,
      ])
        geometry.dispose();
      for (const material of [
        rippleMaterial,
        nodeMaterial,
        linkMaterial,
        shellMaterial,
        ringMaterial,
        coreMaterial,
        haloMaterial,
        moteMaterial,
        backingMaterial,
      ])
        material.dispose();
      backingMaterial.map?.dispose();
      glow.dispose();
      square.dispose();
    },
  };
}

/** Whether the system asks for less motion. */
export function prefersReducedMotion(): boolean {
  return window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
}
