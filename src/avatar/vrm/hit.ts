// Whether a point of the view is on the character: discs around the main joints and the
// points between them, projected to the view. Cheap, and good enough to decide where a
// click belongs.
import type { VRM, VRMHumanBoneName } from "@pixiv/three-vrm";
import * as THREE from "three";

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

/**
 * A test taking a point of the view (-1 to 1 on both axes, y up). `extra` yields further
 * discs to count as the character, as a position in the scene and a radius in metres.
 */
export function createHitTest(
  vrm: VRM,
  camera: THREE.PerspectiveCamera,
  extra: () => [THREE.Vector3, number][],
): (x: number, y: number) => boolean {
  const world = new THREE.Vector3();
  return (x, y) => {
    const fov = (camera.fov * Math.PI) / 180;
    const near = (point: THREE.Vector3, radius: number) => {
      const depth = camera.position.z - point.z;
      const p = point.clone().project(camera);
      const r = radius / (depth * Math.tan(fov / 2));
      return ((x - p.x) * camera.aspect) ** 2 + (y - p.y) ** 2 <= r * r;
    };
    for (const [point, radius] of extra()) if (near(point, radius)) return true;
    const at = (name: VRMHumanBoneName) => vrm.humanoid.getRawBoneNode(name)?.getWorldPosition(world).clone();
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
}
