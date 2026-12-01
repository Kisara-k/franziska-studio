// The orb: a small luminous sphere of nodes and links that shows what the agent is doing.
// An original effect drawn in code, with no image or model file. It serves four roles
// through one mapping from state to motion: an ambient presence while idle, an indicator
// of listening, thinking and speaking, a burst when the character acts, and, on its own,
// a lightweight stand-in for the character.
//
// The look: a bright flared core inside a network of glowing nodes and links, a faceted outer
// shell with a node at each vertex, tilted orbit rings and drifting square motes.
//
// Glow is made with additive sprites, not a bloom pass: a bloom pass would need a second
// render target and loses the window's transparency. Additive light vanishes on a bright
// wallpaper, so every line and node also has a thin deep-blue outline drawn beneath it, and
// the core a pale blue haze: the orb's own shape stays readable without a dark disc behind it.
import * as THREE from "three";
import { LineMaterial } from "three/addons/lines/LineMaterial.js";
import { LineSegments2 } from "three/addons/lines/LineSegments2.js";
import { LineSegmentsGeometry } from "three/addons/lines/LineSegmentsGeometry.js";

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
  /** The size of the view in CSS pixels; line widths are in the same pixels. */
  resize(width: number, height: number): void;
  /** The character started an operation: a short outward burst. */
  burst(): void;
  /** An operation failed: a brief dim flicker. */
  falter(): void;
  /** The character greeted or hopped: a quick extra spin and a brighter beat. */
  nudge(): void;
  dispose(): void;
}

const NODES = 56;
const INNER = 18;
const MOTES = 22;
/** Deep blue of the rings under the nodes: ink on a bright wallpaper, faint on a dark one. */
const INK = 0x16466e;
/** Steel blue of the lines' bodies, readable on bright and dark backgrounds. */
const LINE_BODY = 0x6c9fcc;

function sprite(draw: (ctx: CanvasRenderingContext2D, size: number) => void, size = 64): THREE.CanvasTexture {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  draw(canvas.getContext("2d")!, size);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

const radial = (stops: [number, string][]) =>
  sprite((ctx, size) => {
    const g = ctx.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2);
    for (const [at, colour] of stops) g.addColorStop(at, colour);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, size, size);
  });

const glowTexture = () =>
  radial([
    [0, "rgba(255,255,255,1)"],
    [0.18, "rgba(255,255,255,0.85)"],
    [0.45, "rgba(255,255,255,0.22)"],
    [1, "rgba(255,255,255,0)"],
  ]);

/** A small hard dot with a soft edge, for nodes. */
const dotTexture = () =>
  radial([
    [0, "rgba(255,255,255,1)"],
    [0.3, "rgba(255,255,255,1)"],
    [0.5, "rgba(255,255,255,0.35)"],
    [1, "rgba(255,255,255,0)"],
  ]);

/** The ring of ink around a node, drawn beneath it. */
const dotShadowTexture = () =>
  radial([
    [0, "rgba(255,255,255,0.9)"],
    [0.42, "rgba(255,255,255,0.75)"],
    [0.6, "rgba(255,255,255,0.2)"],
    [1, "rgba(255,255,255,0)"],
  ]);

/** Long thin rays crossing at the centre, the flare of a bright light. */
const flareTexture = () =>
  sprite((ctx, size) => {
    const c = size / 2;
    for (const [w, h, a] of [
      [size, size * 0.05, 1],
      [size * 0.05, size, 1],
      [size * 0.6, size * 0.03, 0.5],
    ] as const) {
      const g = ctx.createRadialGradient(c, c, 0, c, c, Math.max(w, h) / 2);
      g.addColorStop(0, `rgba(255,255,255,${a})`);
      g.addColorStop(1, "rgba(255,255,255,0)");
      ctx.fillStyle = g;
      ctx.fillRect(c - w / 2, c - h / 2, w, h);
    }
  }, 128);

/** A pale square with a blue edge, so it shows on light and dark backgrounds alike. */
const moteTexture = () =>
  sprite((ctx, size) => {
    const a = size * 0.24;
    const s = size * 0.52;
    ctx.fillStyle = "rgba(90,160,210,0.85)";
    ctx.fillRect(a, a, s, s);
    ctx.fillStyle = "rgba(255,255,255,0.95)";
    ctx.fillRect(a + size * 0.05, a + size * 0.05, s - size * 0.1, s - size * 0.1);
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

/** Segment pairs from each point to its nearest neighbours, each pair once. */
function nearestLinks(points: THREE.Vector3[], scale: number, count: number): number[] {
  const out: number[] = [];
  const seen = new Set<string>();
  points.forEach((p, i) => {
    points
      .map((q, j) => ({ j, d: p.distanceToSquared(q) }))
      .filter((n) => n.j !== i)
      .sort((a, b) => a.d - b.d)
      .slice(0, count)
      .forEach(({ j }) => {
        const key = i < j ? `${i}-${j}` : `${j}-${i}`;
        if (seen.has(key)) return;
        seen.add(key);
        out.push(
          p.x * scale,
          p.y * scale,
          p.z * scale,
          points[j].x * scale,
          points[j].y * scale,
          points[j].z * scale,
        );
      });
  });
  return out;
}

const circle = (segments = 72) => {
  const out: number[] = [];
  for (let i = 0; i < segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    const b = ((i + 1) / segments) * Math.PI * 2;
    out.push(Math.cos(a), 0, Math.sin(a), Math.cos(b), 0, Math.sin(b));
  }
  return out;
};

const damp = (current: number, target: number, rate: number, dt: number) =>
  current + (target - current) * (1 - Math.exp(-rate * dt));

/**
 * Builds the orb with the given radius. `color` tints the glow; the core stays near white.
 * Additive blending on a transparent canvas only shows over what is behind the window when
 * colours are premultiplied, which three.js does by default for a transparent renderer.
 */
export function createOrb(radius: number, color = 0x9fdcff, warm = 0xff8a6a): Orb {
  const group = new THREE.Group();
  const tint = new THREE.Color(color);
  const warmTint = new THREE.Color(warm);
  const white = new THREE.Color(0xffffff);
  const glow = glowTexture();
  const dot = dotTexture();
  const dotShadow = dotShadowTexture();
  const flare = flareTexture();
  const square = moteTexture();
  const resolution = new THREE.Vector2(512, 512);
  const additive = {
    transparent: true,
    blending: THREE.AdditiveBlending,
    depthWrite: false,
    depthTest: false,
  };
  const normal = { transparent: true, depthWrite: false, depthTest: false };
  const geometries: { dispose(): void }[] = [];
  const materials: THREE.Material[] = [];
  const lineMaterials: LineMaterial[] = [];
  const own = <L, T extends L>(list: L[], item: T): T => (list.push(item), item);

  /**
   * A glowing line over a wider body of steel blue. The body is opaque: wide lines are drawn
   * as overlapping pieces, and a translucent body would darken at every joint. Returns the
   * group holding both and the glow's material, whose colour and opacity the update sets.
   */
  function strokes(positions: number[], width: number, withBody = true) {
    const holder = new THREE.Group();
    if (withBody) {
      const wide = own(geometries, new LineSegmentsGeometry().setPositions(positions));
      const body = own(materials, new LineMaterial({ color: LINE_BODY, linewidth: width, ...normal }));
      lineMaterials.push(body);
      const outline = new LineSegments2(wide, body);
      outline.renderOrder = 0;
      holder.add(outline);
    }
    const thin = own(geometries, new THREE.BufferGeometry());
    thin.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    const light = own(materials, new THREE.LineBasicMaterial({ color: tint, ...additive }));
    const line = new THREE.LineSegments(thin, light);
    line.renderOrder = 2;
    holder.add(line);
    return { holder, light };
  }

  /** Glowing points with an ink ring beneath each. */
  function dots(positions: THREE.Vector3[], size: number, colours = false) {
    const geometry = own(geometries, new THREE.BufferGeometry().setFromPoints(positions));
    const colourData = new Float32Array(positions.length * 3).fill(1);
    if (colours) geometry.setAttribute("color", new THREE.BufferAttribute(colourData, 3));
    const ink = own(
      materials,
      new THREE.PointsMaterial({
        map: dotShadow,
        color: INK,
        size: size * 1.25,
        opacity: 0.4,
        sizeAttenuation: true,
        ...normal,
      }),
    );
    const light = own(
      materials,
      new THREE.PointsMaterial({
        map: dot,
        color: white,
        vertexColors: colours,
        size,
        sizeAttenuation: true,
        ...additive,
      }),
    );
    const shadow = new THREE.Points(geometry, ink);
    const points = new THREE.Points(geometry, light);
    shadow.renderOrder = 1;
    points.renderOrder = 3;
    const holder = new THREE.Group();
    holder.add(shadow, points);
    return { holder, light, ink, colourData, geometry };
  }

  // The network: nodes on the sphere linked to their neighbours, and a few loose nodes inside.
  const surface = spherePoints(NODES);
  const network = strokes(nearestLinks(surface, radius, 3), 1.6);
  const nodes = dots(
    surface.map((p) => p.clone().multiplyScalar(radius)),
    radius * 0.6,
    true,
  );
  const inside = Array.from({ length: INNER }, (_, i) => {
    const d = spherePoints(INNER)[i];
    return d.multiplyScalar(radius * (0.35 + ((i * 37) % 10) / 22));
  });
  const innerNodes = dots(inside, radius * 0.4);
  const spinning = new THREE.Group();
  spinning.add(network.holder, nodes.holder, innerNodes.holder);

  // A wider faceted shell that turns the other way, with a bright node at each vertex.
  const icosahedron = new THREE.IcosahedronGeometry(radius * 1.55, 0);
  const edges = new THREE.EdgesGeometry(icosahedron);
  const shellLines = strokes(Array.from(edges.attributes.position.array as Float32Array), 1.4);
  edges.dispose();
  const vertexList: THREE.Vector3[] = [];
  const raw = icosahedron.attributes.position;
  for (let i = 0; i < raw.count; i++) {
    const v = new THREE.Vector3().fromBufferAttribute(raw, i);
    if (!vertexList.some((u) => u.distanceToSquared(v) < 1e-8)) vertexList.push(v);
  }
  icosahedron.dispose();
  const shellNodes = dots(vertexList, radius * 0.95);
  const shell = new THREE.Group();
  shell.add(shellLines.holder, shellNodes.holder);

  // Three orbit rings at different tilts.
  const ringShape = circle();
  const ringSpecs = [
    { tilt: 0.5, roll: 0.25, size: 1.2, speed: 0.5 },
    { tilt: -0.95, roll: -0.4, size: 1.34, speed: -0.35 },
    { tilt: 1.35, roll: 0.9, size: 1.1, speed: 0.28 },
  ];
  const rings = ringSpecs.map((spec) => {
    const ring = strokes(ringShape, 1.6);
    ring.holder.rotation.set(spec.tilt, 0, spec.roll);
    ring.holder.scale.setScalar(radius * spec.size);
    return ring;
  });

  // The core: a hot white centre, a blue halo and a flare, over a pale blue haze that is what
  // shows of it on a bright background.
  const hazeMaterial = own(
    materials,
    new THREE.SpriteMaterial({ map: glow, color: 0x7cc6f2, opacity: 0.3, ...normal }),
  );
  const haze = new THREE.Sprite(hazeMaterial);
  haze.renderOrder = -1;
  const coreMaterial = own(materials, new THREE.SpriteMaterial({ map: glow, color: white, ...additive }));
  const core = new THREE.Sprite(coreMaterial);
  const haloMaterial = own(
    materials,
    new THREE.SpriteMaterial({ map: glow, color: tint, opacity: 0.5, ...additive }),
  );
  const halo = new THREE.Sprite(haloMaterial);
  const flareMaterial = own(materials, new THREE.SpriteMaterial({ map: flare, color: white, ...additive }));
  const flareSprite = new THREE.Sprite(flareMaterial);
  for (const s of [core, halo, flareSprite]) s.renderOrder = 4;

  // Square motes drifting around it.
  const moteSeeds = Array.from({ length: MOTES }, (_, i) => ({
    angle: (i / MOTES) * Math.PI * 2 + Math.sin(i * 12.9) * 0.6,
    lift: Math.sin(i * 7.3) * 1.1,
    orbit: 1.65 + ((i * 37) % 10) / 9,
    speed: 0.12 + ((i * 53) % 10) / 60,
  }));
  const motePositions = new Float32Array(MOTES * 3);
  const moteColors = new Float32Array(MOTES * 3).fill(1);
  const moteGeometry = own(geometries, new THREE.BufferGeometry());
  moteGeometry.setAttribute("position", new THREE.BufferAttribute(motePositions, 3));
  moteGeometry.setAttribute("color", new THREE.BufferAttribute(moteColors, 3));
  const moteMaterial = own(
    materials,
    new THREE.PointsMaterial({
      map: square,
      color: white,
      vertexColors: true,
      size: radius * 0.9,
      opacity: 0.8,
      sizeAttenuation: true,
      ...normal,
    }),
  );
  const motes = new THREE.Points(moteGeometry, moteMaterial);
  motes.renderOrder = 3;

  // A ripple facing the viewer: drawn inward while listening, sent outward with the voice
  // and with a burst.
  const rippleShape: number[] = [];
  for (let i = 0; i < ringShape.length; i += 3) rippleShape.push(ringShape[i], ringShape[i + 2], 0);
  // Light only: it fades, which an opaque body cannot.
  const ripple = strokes(rippleShape, 0, false);

  // Everything floats together.
  const body = new THREE.Group();
  body.add(
    haze,
    halo,
    core,
    flareSprite,
    spinning,
    shell,
    ...rings.map((r) => r.holder),
    motes,
    ripple.holder,
  );
  group.add(body);
  // A group's render order applies to everything inside it, so the inner group needs the same
  // order to keep the outlines beneath the light.
  group.renderOrder = body.renderOrder = 10;

  let time = 0;
  let spin = 0;
  let brightness = 0.5;
  let pulse = 0;
  let ringScale = 1;
  let bursting = 0;
  let faltering = 0;
  let kick = 0;
  let ripplePhase = 0;
  const scratch = new THREE.Color();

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
    const brightTarget = mode === "idle" ? 0.62 : mode === "listening" ? 0.85 : 1;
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
    const swell = acting >= 0 ? 1 + 0.4 * Math.sin(acting * Math.PI) : 1;
    // Lines run from the tint toward white as the orb brightens.
    const lineColour = scratch.copy(hue).lerp(white, 0.25 + 0.3 * pulse);

    spinning.rotation.y += turning * dt;
    spinning.rotation.x = Math.sin(time * 0.3) * 0.25 * motion;
    shell.rotation.y -= turning * 0.6 * dt;
    shell.rotation.z += turning * 0.25 * dt;
    shell.scale.setScalar(swell);
    shellLines.light.color.copy(lineColour);
    shellLines.light.opacity = Math.min(1, (0.45 + (acting >= 0 ? 0.5 * (1 - acting) : 0)) * level);
    shellNodes.light.opacity = Math.min(1, 0.9 * level + 0.1);
    rings.forEach((ring, i) => {
      const spec = ringSpecs[i];
      ring.holder.scale.setScalar(radius * spec.size * ringScale * swell);
      ring.light.color.copy(lineColour);
      ring.light.opacity = Math.min(1, 0.55 * level);
      if (reduced) return;
      ring.holder.rotation.y += spec.speed * (0.4 + turning) * pace * dt;
      // The rings' planes wobble slowly, like orbits that precess.
      ring.holder.rotation.x = spec.tilt + Math.sin(time * (0.37 + i * 0.11) + i * 2) * 0.18 * motion;
    });
    network.light.color.copy(lineColour);
    network.light.opacity = Math.min(
      1,
      (0.5 + (mode === "thinking" ? 0.2 : 0) + (acting >= 0 ? 0.4 * (1 - acting) : 0)) * level,
    );

    // Nodes: a soft twinkle, or lit one after another while thinking.
    for (let i = 0; i < NODES; i++) {
      const wave =
        mode === "thinking" && !reduced
          ? 0.35 + 0.65 * Math.max(0, Math.sin(time * 5 * pace - i * 0.55))
          : 0.8 + 0.2 * motion * Math.sin(time * (1.1 + (i % 7) * 0.23) + i * 2.4);
      const c = (i % 4 === 0 ? white : hue)
        .clone()
        .lerp(white, 0.5)
        .multiplyScalar(Math.min(1.4, wave * level * 1.5));
      nodes.colourData[i * 3] = c.r;
      nodes.colourData[i * 3 + 1] = c.g;
      nodes.colourData[i * 3 + 2] = c.b;
    }
    nodes.geometry.attributes.color.needsUpdate = true;
    innerNodes.light.opacity = Math.min(1, 0.7 * level);

    core.scale.setScalar(radius * (0.9 + pulse * 0.8));
    coreMaterial.opacity = Math.min(1, 0.7 + pulse * 0.3) * Math.min(1, level * 1.5);
    halo.scale.setScalar(radius * (2.6 + pulse * 1.2) * swell);
    haloMaterial.opacity = Math.min(1, (0.55 + pulse * 0.35) * level);
    haloMaterial.color.copy(hue);
    flareSprite.scale.setScalar(radius * (2.2 + pulse * 1.6) * swell);
    flareMaterial.rotation = Math.sin(time * 0.4) * 0.12 * motion;
    flareMaterial.opacity = Math.min(1, (0.45 + pulse * 0.5) * level);
    haze.scale.setScalar(radius * (2.8 + pulse * 0.6) * swell);
    hazeMaterial.opacity = Math.min(0.45, (0.2 + pulse * 0.15) * Math.min(1.2, level * 1.4));
    hazeMaterial.color.copy(hue).lerp(scratch.set(0x4aa3e0), 0.5);

    // Motes drift, and fly outward during a burst.
    const reach = acting >= 0 ? 1 + 0.8 * Math.sin(acting * Math.PI) : 1;
    moteSeeds.forEach((m, i) => {
      m.angle += m.speed * (1 + turning * 1.5) * pace * dt;
      const r = radius * m.orbit * reach;
      motePositions[i * 3] = Math.cos(m.angle) * r;
      motePositions[i * 3 + 1] = (m.lift + Math.sin(time * 0.7 + i) * 0.15 * motion) * radius;
      motePositions[i * 3 + 2] = Math.sin(m.angle) * r * 0.6;
      // Each mote glints on its own rhythm.
      const glint = 1 - 0.35 * motion * (0.5 + 0.5 * Math.sin(time * (1.6 + (i % 5) * 0.37) + i * 1.7));
      moteColors[i * 3] = moteColors[i * 3 + 1] = moteColors[i * 3 + 2] = glint;
    });
    moteGeometry.attributes.position.needsUpdate = true;
    moteGeometry.attributes.color.needsUpdate = true;
    moteMaterial.opacity = Math.min(1, 0.5 * level + 0.5);

    // The ripple: inward while listening, outward with the voice or a burst, none otherwise.
    const outward = acting >= 0 || mode === "speaking";
    const rippling = !reduced && (acting >= 0 || mode === "speaking" || mode === "listening");
    ripplePhase =
      (ripplePhase + dt * (acting >= 0 ? 1.6 : mode === "speaking" ? 0.9 + pulse : 0.7) * pace) % 1;
    const p = outward ? ripplePhase : 1 - ripplePhase;
    ripple.holder.scale.setScalar(radius * (1 + 1.5 * p));
    const strength = acting >= 0 ? 1 : mode === "speaking" ? 0.35 + 0.65 * pulse : 0.7;
    const rippleOpacity = rippling
      ? Math.min(1, (outward ? 1 - p : p * (1 - p) * 4) * 0.6 * strength * level * motion)
      : damp(ripple.light.opacity, 0, 8, dt);
    ripple.light.opacity = rippleOpacity;
    ripple.light.color.copy(lineColour);

    bursting = Math.max(0, bursting - dt);
    faltering = Math.max(0, faltering - dt);
  }

  return {
    group,
    extent: radius * 2.9,
    update,
    resize(width, height) {
      resolution.set(width, height);
      for (const m of lineMaterials) m.resolution.copy(resolution);
    },
    burst: () => (bursting = 0.9),
    falter: () => (faltering = 0.6),
    nudge: () => (kick = 1),
    dispose() {
      for (const g of geometries) g.dispose();
      for (const m of materials) m.dispose();
      for (const t of [glow, dot, dotShadow, flare, square]) t.dispose();
    },
  };
}

/** Whether the system asks for less motion. */
export function prefersReducedMotion(): boolean {
  return window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
}
