// Puts a performance on a VRM model: which bones and expressions take which of its values.
// Every bone has one writer, here, and every value arriving is already eased, so the rig
// only adds things up.
import type { VRM, VRMHumanBoneName } from "@pixiv/three-vrm";
import { EMOTIONS } from "../behavior/face";
import type { Performance } from "../behavior/performer";
import { WAVE_ELBOW, WAVE_UPPER } from "../gestures";

/** Arms hang about 15 degrees out from the body, enough to clear a flared skirt or coat. */
const ARM_DOWN = 1.31;

export function createRig(vrm: VRM, height: number) {
  // A VRM 0.x model is turned to face the viewer, which mirrors its bones' x and z.
  const mirror = vrm.meta.metaVersion === "0" ? -1 : 1;
  const bone = (name: VRMHumanBoneName) => vrm.humanoid.getNormalizedBoneNode(name);
  /** Sets a bone's rotation, written for a model that faces the viewer natively. */
  const turn = (name: VRMHumanBoneName, x: number, y: number, z: number) =>
    bone(name)?.rotation.set(x * mirror, y, z * mirror);
  // The wave turns the forearm and the hand about their length before bending them, which
  // needs the twist applied first.
  for (const name of ["rightLowerArm", "rightHand"] as const) bone(name)?.rotation.reorder("ZYX");
  const hips = bone("hips");
  const restX = hips?.position.x ?? 0;
  const restY = hips?.position.y ?? height * 0.52;
  const legLength = Math.max(0.3, restY);

  return {
    mirror,
    bone,
    /** The body: spine, head, legs and arms. Skipped while a user animation has the body. */
    pose(p: Performance) {
      const { posture: po, gaze, gesture: g, held, sit, time } = p;
      const breath = Math.sin(po.breath) * po.breathDepth;
      const stand = 1 - sit;
      const sway = Math.sin(po.swayPhase) * po.sway * (1 - sit * 0.5) * (1 - held.weight);
      const talk = po.speaking;
      const think = po.thinking;
      const waving = g.wave.raise;

      turn(
        "spine",
        0.012 * breath + po.listening * 0.05 + po.lean - g.recoil * 0.07 - g.chest * 0.015,
        sway * 0.012,
        sway * 0.01 + held.swing * 0.2,
      );
      turn("chest", 0.015 * breath - g.chest * 0.045, 0, -waving * 0.03);
      // Shoulders rise with a shrug, a deep breath, a fright and when hanging by the arms.
      // The upper arms turn back by as much, so the arms keep hanging as the shoulders rise.
      const lift = po.shoulders + g.shrug * 0.24 + g.chest * 0.07 + g.recoil * 0.1 + held.weight * 0.16;
      turn("leftShoulder", 0, 0, lift);
      turn("rightShoulder", 0, 0, -lift);

      turn("neck", -gaze.headPitch * 0.25 + po.headPitch * 0.4, gaze.headYaw * 0.3 + g.shake * 0.4, 0);
      turn(
        "head",
        -gaze.headPitch * 0.45 +
          po.headPitch * 0.6 +
          g.nod +
          talk * Math.sin(time * 5.3) * 0.02 -
          g.chest * 0.04,
        gaze.headYaw * 0.5 + g.shake * 0.6,
        // Tipped while thinking, the other way while listening, toward a raised hand, and
        // against the swing when carried.
        think * 0.13 -
          po.listening * 0.08 +
          po.headTilt +
          talk * Math.sin(time * 2.1) * 0.02 +
          g.shrug * 0.07 +
          waving * 0.07 -
          held.swing * 0.3,
      );

      // Lower body. Standing, the weight moves slowly from one leg to the other: the hips
      // slide and tip toward the standing leg while both legs lean back the other way, so
      // the feet stay where they are, and the free leg's knee softens. A crouch drops the
      // hips by what the bent knees take off the legs. Seated, the thighs come forward and
      // the lower legs hang and swing a little; carried, the legs trail behind.
      const crouch = g.crouch * 0.5 * stand;
      const shift = Math.sin(po.shiftPhase) * (1 - 0.5 * think) * stand * (1 - held.weight);
      const slide = shift * 0.016;
      const lean = Math.atan2(slide, legLength);
      const tip = shift * 0.022;
      const sink = legLength * (1 - Math.cos(crouch / 2));
      if (hips) {
        hips.position.y = restY + g.lift - sink + breath * 0.002 - Math.abs(shift) * 0.003;
        hips.position.x = restX + slide * mirror;
        turn("hips", -sit * 0.06, sway * 0.015, tip + held.swing * 0.12);
      }
      const air = Math.max(g.air, held.weight);
      (["left", "right"] as const).forEach((name, i) => {
        const side = i === 0 ? 1 : -1;
        const knee = Math.max(0, shift * side) * 0.09 + crouch + held.weight * 0.18;
        const dangle = Math.sin(time * 1.5 + i * Math.PI) * 0.13 * sit;
        // Perched on an edge with the legs hanging: the thighs come forward only a little.
        // Seen from the front that reads as sitting, and a skirt stays where it belongs,
        // which it does not with the thighs level.
        turn(`${name}UpperLeg`, -knee * 0.5 - sit * 0.4, 0, lean - tip + held.swing * 0.55);
        turn(`${name}LowerLeg`, knee + sit * 0.52 + dangle, 0, 0);
        // In the air, and hanging from a seat, the toes point down a little.
        turn(`${name}Foot`, -knee * 0.5 + air * 0.25 + sit * 0.22, 0, -lean);
      });

      // Arms: relaxed at the sides, further out with some moods, a fright or when carried.
      const d =
        ARM_DOWN +
        lift -
        g.air * 0.3 -
        po.armOut -
        g.recoil * 0.28 -
        g.shrug * 0.08 -
        held.weight * 0.4 -
        sit * 0.06;
      // A shrug turns the forearms out to the sides, palms opening upward.
      const open = g.shrug * 0.55;
      turn("leftUpperArm", 0, 0, -d + 0.02 * breath + talk * 0.05 * Math.sin(time * 2.3));
      turn("leftLowerArm", 0, -0.12 - talk * 0.25 * (0.5 + 0.5 * Math.sin(time * 2.9)) - g.shrug * 0.3, open);
      turn("leftHand", open * 1.2, 0, 0);
      // Right arm: down at rest, bent toward the chin while thinking. To wave, the upper arm
      // goes out and a little forward to just below the shoulder, the elbow bends so the
      // forearm stands up, forearm and wrist turn the palm to the viewer, and the forearm
      // swings side to side about the elbow with the hand trailing it.
      const ruZ = d + waving * (WAVE_UPPER - d) - think * 0.25 * (1 - waving);
      turn("rightUpperArm", think * -0.5 * (1 - waving), waving * 0.25, ruZ + 0.02 * breath);
      turn(
        "rightLowerArm",
        waving * -0.7,
        (0.12 + think * 1.9 + talk * 0.2 * (0.5 + 0.5 * Math.sin(time * 2.5 + 1)) + g.shrug * 0.3) *
          (1 - waving),
        waving * (WAVE_ELBOW - WAVE_UPPER) + g.wave.swing - open * (1 - waving),
      );
      turn("rightHand", waving * -0.85 + open * 1.2 * (1 - waving), 0, g.wave.flick);
    },
    /** The face: expression, lids and mouth. Always applied. */
    face(p: Performance) {
      const manager = vrm.expressionManager;
      if (!manager) return;
      for (const name of EMOTIONS) manager.setValue(name, p.face[name]);
      manager.setValue("blink", p.lid);
      manager.setValue("aa", p.mouth.aa);
      manager.setValue("ih", p.mouth.ih);
      manager.setValue("oh", p.mouth.oh);
    },
  };
}

export type Rig = ReturnType<typeof createRig>;
