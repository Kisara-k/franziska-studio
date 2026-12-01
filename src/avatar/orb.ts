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
  /** The user asked the system for less motion: no spin, no drift, a steady glow. */
  reduced: boolean;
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
  const moteGeometry = new THREE.BufferGeometry();
  moteGeometry.setAttribute("position", new THREE.BufferAttribute(motePositions, 3));
  const moteMaterial = new THREE.PointsMaterial({
    map: square,
    color: white,
    size: radius * 0.2,
    opacity: 0.55,
    sizeAttenuation: true,
    ...additive,
  });
  const motes = new THREE.Points(moteGeometry, moteMaterial);

  const spinning = new THREE.Group();
  spinning.add(nodes, links);
  group.add(backing, halo, core, spinning, shell, ...rings, motes);
  group.renderOrder = 10;

  let time = 0;
  let spin = 0;
  let brightness = 0.5;
  let pulse = 0;
  let ringScale = 1;
  let bursting = 0;
  let faltering = 0;

  function update(dt: number, state: OrbState) {
    time += dt;
    const { mode, reduced } = state;
    const acting = bursting > 0 ? 1 - bursting / 0.9 : -1;

    // What each state asks for.
    const spinTarget = reduced
      ? 0
      : mode === "thinking"
        ? 1.1
        : mode === "speaking"
          ? 0.35
          : mode === "listening"
            ? 0.08
            : 0.16;
    const brightTarget = mode === "idle" ? 0.5 : mode === "listening" ? 0.8 : 0.95;
    const ringTarget = mode === "listening" ? 0.84 : mode === "thinking" ? 1.08 : 1;
    spin = damp(spin, spinTarget, 3, dt);
    brightness = damp(brightness, brightTarget, 4, dt);
    ringScale = damp(ringScale, ringTarget, 5, dt);

    // The core beats with the voice while speaking, breathes otherwise.
    const beat =
      mode === "speaking"
        ? state.level > 0.01
          ? Math.min(1, state.level * 6)
          : 0.45 + 0.35 * Math.abs(Math.sin(time * 7.5))
        : mode === "listening"
          ? 0.3 + 0.2 * Math.sin(time * 4.2)
          : 0.12 + 0.1 * Math.sin(time * 1.3);
    pulse = damp(pulse, reduced ? 0.2 : beat, 14, dt);

    // An error dims it for a moment and warms the colour.
    const flicker = faltering > 0 ? 0.35 + 0.3 * Math.abs(Math.sin(faltering * 40)) : 1;
    const hue = faltering > 0 ? warmTint : tint;
    const level = brightness * flicker * state.intensity;

    spinning.rotation.y += spin * dt;
    spinning.rotation.x = Math.sin(time * 0.3) * 0.25 * (reduced ? 0 : 1);
    shell.rotation.y -= spin * 0.6 * dt;
    shell.rotation.z += spin * 0.25 * dt;
    const swell = acting >= 0 ? 1 + 0.4 * Math.sin(acting * Math.PI) : 1;
    shell.scale.setScalar(swell);
    shellMaterial.opacity = Math.min(1, (0.2 + (acting >= 0 ? 0.5 * (1 - acting) : 0)) * level * 1.6);
    shellMaterial.color.copy(hue);
    rings.forEach((ring, i) => {
      ring.scale.setScalar(radius * (1.18 + i * 0.16) * ringScale * swell);
      if (!reduced) ring.rotation.y += (i === 0 ? 0.5 : -0.35) * (0.4 + spin) * dt;
    });
    ringMaterial.opacity = Math.min(1, 0.32 * level * 1.5);
    linkMaterial.opacity = Math.min(
      1,
      (0.28 + (mode === "thinking" ? 0.18 : 0) + (acting >= 0 ? 0.4 * (1 - acting) : 0)) * level * 1.5,
    );
    linkMaterial.color.copy(hue);

    // Nodes: an even glow, or lit one after another while thinking.
    for (let i = 0; i < NODES; i++) {
      const wave =
        mode === "thinking" && !reduced ? 0.35 + 0.65 * Math.max(0, Math.sin(time * 5 - i * 0.55)) : 0.75;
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
      if (!reduced) m.angle += m.speed * (1 + spin * 1.5) * dt;
      const r = radius * m.orbit * reach;
      motePositions[i * 3] = Math.cos(m.angle) * r;
      motePositions[i * 3 + 1] = (m.lift + Math.sin(time * 0.7 + i) * 0.15) * radius * (reduced ? 0.8 : 1);
      motePositions[i * 3 + 2] = Math.sin(m.angle) * r * 0.6;
    });
    moteGeometry.attributes.position.needsUpdate = true;
    moteMaterial.opacity = Math.min(1, 0.5 * level * 1.4);

    bursting = Math.max(0, bursting - dt);
    faltering = Math.max(0, faltering - dt);
  }

  return {
    group,
    extent: radius * 2.9,
    update,
    burst: () => (bursting = 0.9),
    falter: () => (faltering = 0.6),
    dispose() {
      for (const geometry of [nodeGeometry, linkGeometry, shellGeometry, ringGeometry, moteGeometry])
        geometry.dispose();
      for (const material of [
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
