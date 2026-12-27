/**
 * The city scene layer.
 *
 * Everything here uploads geometry that Rust already derived. The renderer's job
 * is to decode base64 buffers into `BufferGeometry`, resolve a material key into a
 * `MeshStandardMaterial`, and drive the traffic and signal animation. It must not
 * re-derive geometry: the lane graph the paint was drawn from and the lane graph
 * the traffic follows are the same data, and a renderer that rebuilt either would
 * eventually disagree with the other.
 *
 * The one thing this layer *does* decide is appearance, and it decides it
 * physically. Every colour here is a reflectance; every light is a real light; the
 * tone curve is a filmic curve. Nothing is brightened to look better, because a
 * render that has been brightened to look better is the thing this project is
 * trying to stop producing.
 */

import { applyGroundKind, GROUND_KIND } from "./parcelGround";
import * as THREE from "three";

import { carMaterials } from "./carMaterials";

import { patchBark } from "./bark";
import { applyAntiTiling } from "./antiTile";
import { patchElevationMaterial } from "./elevation";
import { createFacadeMaterial, facadeTableTexture } from "./facade";
import { patchCorrugation } from "./corrugated";
import { patchWeathering } from "./weathering";
import { applyGrassFur } from "./grassFur";
import { buildSignTextures } from "./signs";
import { cityQuality } from "./quality";

/** One vertex buffer group from the payload. */
export interface SceneMesh {
  material: string;
  /** base64 little-endian `f32`, three per vertex. */
  positions: PayloadBuffer;
  /** base64 little-endian `f32`, three per vertex. */
  normals: PayloadBuffer;
  /** base64 `u8` RGBA, four per vertex. Present only where the material is tinted. */
  colors?: PayloadBuffer;
  /** base64 little-endian `f32`, two per vertex, **in metres**. */
  uvs?: PayloadBuffer;
  /** base64 little-endian `u32`. */
  indices: PayloadBuffer;
  /** The instance list this geometry is drawn with, if it is a prototype. */
  instanceOf?: string;
  vertexCount: number;
  triangleCount: number;
  castShadow: boolean;
  receiveShadow: boolean;
  alphaCutout: boolean;
  dynamic: boolean;
  /** `normals` is one signed byte per component (snorm8) instead of `f32`. */
  normalsSnorm?: boolean;
}

/** A shared instance list: ten floats per instance. */
export interface SceneInstances {
  key: string;
  count: number;
  data: PayloadBuffer;
}

export interface SceneTexture {
  name: string;
  width: number;
  height: number;
  tileWidthM: number;
  tileHeightM: number;
  hasNormalSource: boolean;
  data: PayloadBuffer;
}

export interface SignalLamp {
  /** 0 red, 1 yellow, 2 green. */
  aspect: number;
  position: [number, number, number];
}

export interface SignalRig {
  id: string;
  junction: number;
  road: number;
  axis: "ns" | "ew";
  lamps: SignalLamp[];
}

export interface AgentPose {
  x: number;
  y: number;
  z: number;
  heading: number;
  speed: number;
  colour: number;
  stopped: boolean;
}

export interface TrafficState {
  time: number;
  agents: AgentPose[];
  aspects: number[];
  stalled: string[];
}

export interface CityScene {
  version: number;
  seed: number;
  /** World kilometre point the local frame's origin sits at. */
  origin: [number, number];
  rotationRadians: number;
  /** Local extent, metres: `minX, minZ, maxX, maxZ`. */
  extentM: [number, number, number, number];
  meshes: SceneMesh[];
  instances: SceneInstances[];
  textures: SceneTexture[];
  signals: SignalRig[];
  traffic: TrafficState;
  stats: Record<string, unknown>;
}

// --- buffer decoding --------------------------------------------------------

/**
 * A payload buffer: base64 text straight off the wire, or bytes/typed array that
 * `cityLoader` already decoded in a worker (which is what keeps a 160 MB scene
 * off the main thread). Every decoder below accepts either.
 */
export type PayloadBuffer = string | ArrayBufferView;

export function base64ToBytes(input: PayloadBuffer): Uint8Array {
  if (typeof input !== "string") {
    return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
  }
  const base64 = input;
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

/**
 * Decode a base64 little-endian `f32` buffer.
 *
 * A 400 MB JSON document cannot be parsed with `JSON.parse` in reasonable memory,
 * and a city scene is tens of megabytes of vertex data, so the payload is base64
 * rather than a JSON array of numbers.
 */
export function decodeFloats(base64: PayloadBuffer, expected: number): Float32Array {
  if (base64 instanceof Float32Array) {
    if (base64.length !== expected) throw new Error(`buffer is ${base64.length} floats, expected ${expected}`);
    return base64;
  }
  const bytes = base64ToBytes(base64);
  // Every buffer is a whole number of 4-byte elements; a mismatch means the
  // payload and the renderer disagree about the schema, and silently
  // reinterpreting it would produce garbage geometry instead of an error.
  if (bytes.length !== expected * 4) {
    throw new Error(`buffer is ${bytes.length} bytes, expected ${expected * 4}`);
  }
  // Copy into a correctly-aligned view: `Uint8Array` from `atob` has no
  // guarantee of 4-byte alignment, and `Float32Array` requires it.
  const copy = bytes.slice();
  return new Float32Array(copy.buffer, 0, expected);
}

export function decodeIndices(base64: PayloadBuffer, expected: number): Uint32Array {
  if (base64 instanceof Uint32Array) {
    if (base64.length !== expected) throw new Error(`index buffer is ${base64.length} entries, expected ${expected}`);
    return base64;
  }
  const bytes = base64ToBytes(base64);
  if (bytes.length !== expected * 4) {
    throw new Error(`index buffer is ${bytes.length} bytes, expected ${expected * 4}`);
  }
  const copy = bytes.slice();
  return new Uint32Array(copy.buffer, 0, expected);
}

// --- materials --------------------------------------------------------------

/**
 * Aspects 0 red, 1 yellow, 2 green, plus the unlit state.
 *
 * The lit values are emissive rather than diffuse: a signal lamp that is *off* in
 * daylight still shows its own colour, and one that is *on* is a light source.
 * Driving both from the same number is why the previous render's signals were
 * either invisible or painted-on.
 */
const ASPECT_EMISSIVE = [0xff2a18, 0xffb400, 0x18ff5a];
const ASPECT_OFF = [0x2a0a08, 0x2a2208, 0x0a2a16];

export interface MaterialCatalogue {
  get(key: string): THREE.Material;
  /** Texture-backed materials need their normal map regenerated from alpha. */
  readonly textures: THREE.DataTexture[];
  /** Signal lenses, one instanced sphere per aspect, all lamps in one draw. */
  readonly lamps: THREE.InstancedMesh[];
  readonly missing: Set<string>;
  /**
   * Material keys whose UV buffer did not match its vertex count.
   *
   * This is a real defect in the scene layer, not a rendering problem: a group
   * that receives both `quad` (UVs optional) and `quad_uv` (UVs mandatory) ends
   * up with fewer UVs than vertices, and the UVs that are present are silently
   * attributed to the wrong vertices. The result is exactly the vertical-streak
   * facades this renderer was written to eliminate.
   */
  readonly uvMismatch: Set<string>;
  /**
   * Deferred work (normal-map relief) that must run before the materials are
   * drawn. `beginCityBuild` drains it; run each entry once, in order.
   */
  readonly pending: Array<() => void>;
  dispose(): void;
}

/** Every material key the scene can emit, so a missing one is a loud error. */
const FACADE_COUNT = 24;

const TREE_LEAF_PREFIX = "leaf/";

/**
 * Build every material the city binds.
 *
 * `signalLampCapacity` must be at least the number of lamps the scene will place.
 * An `InstancedMesh`'s capacity is fixed at construction, and `setMatrixAt` past
 * it is a silent no-op — so an under-sized mesh does not draw fewer lamps, it
 * asks the GPU to draw more instances than its attribute buffer holds, and reads
 * past the end of it. That is undefined behaviour rather than an error: it
 * produced a screen-filling dark polygon in front of the entire city, from a
 * 0.17 m sphere, and nothing in the frame counter hinted at it.
 *
 * The `repeat` of every texture is the reciprocal of its physical tile size,
 * because UVs arrive in metres. That one line is the whole reason a 30-storey
 * tower and a 4-storey slab both show correctly scaled windows, and it is exactly
 * what the previous renderer got wrong: it emitted UVs in scene units, so every
 * wall sampled a single near-uniform texel and came out as a vertical streak.
 */
/**
 * Textures shared by every tile of a city.
 *
 * Each streamed tile ships the same baked texture set. Building it per tile means
 * decoding, uploading and mip-mapping a few dozen textures (and deriving their
 * normal maps) once per tile, then holding all of them in GPU memory at once: the
 * stall on a desktop and the out-of-memory kill on a phone. Textures with the same
 * name, size and content are one GPU object, released when the last tile using it
 * is dropped.
 */
const sharedTextures = new Map<string, { texture: THREE.DataTexture; refs: number }>();

function textureFingerprint(source: SceneTexture): string {
  const bytes = base64ToBytes(source.data);
  let hash = 2166136261;
  const stride = Math.max(1, Math.floor(bytes.length / 257));
  for (let i = 0; i < bytes.length; i += stride) hash = Math.imul(hash ^ bytes[i], 16777619);
  return `${source.name}|${source.width}x${source.height}|${bytes.length}|${(hash >>> 0).toString(36)}`;
}

export function createMaterials(
  textures: SceneTexture[],
  signalLampCapacity = 64,
): MaterialCatalogue {
  const sources = new Map<string, SceneTexture>();
  for (const texture of textures) sources.set(texture.name, texture);

  const built: THREE.Material[] = [];
  const builtTextures: THREE.DataTexture[] = [];
  /** Keys of the shared textures this catalogue holds a reference to. */
  const held: string[] = [];
  const keyOf = new Map<string, string>();
  const cache = new Map<string, THREE.DataTexture>();
  const missing = new Set<string>();
  /** Materials whose UV buffer is short; see `geometryFor`. */
  const uvMismatch = new Set<string>();
  const table = new Map<string, THREE.Material>();
  /** Materials built the first time something asks for them. */
  const lazy = new Map<string, () => void>();

  const textureFor = (name: string): THREE.DataTexture | null => {
    const cached = cache.get(name);
    if (cached) return cached;
    const source = sources.get(name);
    if (!source) return null;
    const sharedKey = textureFingerprint(source);
    const shared = sharedTextures.get(sharedKey);
    if (shared) {
      shared.refs += 1;
      held.push(sharedKey);
      keyOf.set(name, sharedKey);
      cache.set(name, shared.texture);
      return shared.texture;
    }
    const texture = new THREE.DataTexture(
      base64ToBytes(source.data),
      source.width,
      source.height,
      THREE.RGBAFormat,
    );
    texture.wrapS = THREE.RepeatWrapping;
    texture.wrapT = THREE.RepeatWrapping;
    // A road marking seen at a grazing angle is the worst case for aliasing in
    // the whole scene, so anisotropy is not optional.
    texture.anisotropy = cityQuality.anisotropy;
    texture.magFilter = THREE.LinearFilter;
    texture.minFilter = THREE.LinearMipmapLinearFilter;
    texture.generateMipmaps = true;
    texture.colorSpace = THREE.SRGBColorSpace;
    /**
     * `flipY = false` is load-bearing, and it is the default, which is exactly
     * why it is stated here.
     *
     * A `DataTexture` built from a raw byte array samples **row 0** at `V = 0`.
     * Rust bakes row 0 as the *top* of the image, so `V` counts downward through
     * the image as `V` increases. Every facade's `V` coordinate therefore counts
     * *down* the wall from its head — `buildings::facade_wall` anchors `V = 0` at
     * the parapet for exactly this reason. Setting `flipY = true` here, or
     * flipping the convention in Rust without flipping it here, renders every
     * building upside down with its floor lines in the wrong place, and nothing
     * errors.
     */
    texture.flipY = false;
    // UVs are metres; one tile covers the texture's physical size.
    // U is metres along the wall for every material. V is metres too, except on
    // the `facade/NN` tiles, whose V is already measured in *tile heights* (so
    // that floor lines land on multiples of a quarter tile). Dividing that V by the
    // tile's height again stretched each window column ~11x, which is the
    // "striped building" defect.
    const vInTiles = name.startsWith("facade/") || name.startsWith("cnshop/");
    texture.repeat.set(1 / source.tileWidthM, vInTiles ? 1 : 1 / source.tileHeightM);
    texture.needsUpdate = true;
    cache.set(name, texture);
    sharedTextures.set(sharedKey, { texture, refs: 1 });
    held.push(sharedKey);
    keyOf.set(name, sharedKey);
    return texture;
  };

  /**
   * Derive a normal map from a texture's height field.
   *
   * The height lives in the **alpha** channel, which is what `hasNormalSource`
   * promises. It used to be read from luminance, which is a silent mismatch: the
   * bake put the relief in alpha precisely so the albedo could stay independent of
   * it, and reading luminance produced a normal map of whatever the roof's colour
   * happened to be. Alpha is used when it carries variation, and luminance is
   * accepted as a fallback so a texture that sets the flag without encoding a
   * field still gets relief rather than a flat plane.
   *
   * Sampling is 4-connected rather than Sobel. The height field is already smooth
   * at bake resolution, and a wide kernel over a low-resolution field flattens
   * real relief into noise that shimmers under a moving sun.
   */
  /**
   * The map itself is created at once (materials need the object) as a flat
   * normal, and the relief is computed later by a job on `pending`. A caller
   * that draws before running the jobs gets flat surfaces, not a wrong image;
   * `beginCityBuild` runs them, a few per slice, before it uploads geometry.
   */
  const pending: Array<() => void> = [];
  const normalFor = (name: string, strength: number): THREE.DataTexture | null => {
    const source = sources.get(name);
    if (!source?.hasNormalSource) return null;
    const key = `${name}#normal`;
    const cached = cache.get(key);
    if (cached) return cached;
    const albedo = textureFor(name);
    if (!albedo) return null;
    const normalKey = `${keyOf.get(name)}#normal#${strength}`;
    const sharedNormal = sharedTextures.get(normalKey);
    if (sharedNormal) {
      sharedNormal.refs += 1;
      held.push(normalKey);
      cache.set(key, sharedNormal.texture);
      return sharedNormal.texture;
    }
    const { width, height } = source;
    const normal = new Uint8Array(width * height * 4);
    for (let index = 0; index < normal.length; index += 4) {
      normal[index] = 128;
      normal[index + 1] = 128;
      normal[index + 2] = 255;
      normal[index + 3] = 255;
    }
    const map = new THREE.DataTexture(normal, width, height, THREE.RGBAFormat);
    map.wrapS = THREE.RepeatWrapping;
    map.wrapT = THREE.RepeatWrapping;
    map.flipY = false;
    map.anisotropy = cityQuality.anisotropy;
    map.minFilter = THREE.LinearMipmapLinearFilter;
    map.generateMipmaps = true;
    map.repeat.copy(albedo.repeat);
    map.needsUpdate = true;
    cache.set(key, map);
    sharedTextures.set(normalKey, { texture: map, refs: 1 });
    held.push(normalKey);
    // Three small jobs' worth per texture: the height field, then row bands.
    let field: Float32Array | null = null;
    pending.push(() => {
      const pixels = albedo.image.data as Uint8Array;
      // Decide once which channel carries the field, rather than per texel:
      // mixing the two inside a single normal map produces a seam down the
      // middle of it.
      let lowest = 255;
      let highest = 0;
      for (let index = 3; index < pixels.length; index += 4) {
        lowest = Math.min(lowest, pixels[index]);
        highest = Math.max(highest, pixels[index]);
      }
      const alphaCarries = highest - lowest > 8;
      // Sampled into a plain height array first: the derivative loop then reads
      // neighbours by index (wrapping), instead of calling a closure four times
      // a texel, and `Math.sqrt` replaces `Math.hypot`, which is far slower.
      field = new Float32Array(width * height);
      for (let index = 0; index < field.length; index += 1) {
        const p = index * 4;
        field[index] = alphaCarries
          ? pixels[p + 3] / 255
          : (pixels[p] * 0.2126 + pixels[p + 1] * 0.7152 + pixels[p + 2] * 0.0722) / 255;
      }
    });
    const bands = 4;
    for (let band = 0; band < bands; band += 1) {
      pending.push(() => {
        const heightField = field as Float32Array;
        for (let y = Math.floor((height * band) / bands); y < Math.floor((height * (band + 1)) / bands); y += 1) {
          const up = ((y + height - 1) % height) * width;
          const row = y * width;
          const down = ((y + 1) % height) * width;
          for (let x = 0; x < width; x += 1) {
            const left = (x + width - 1) % width;
            const right = (x + 1) % width;
            const nx = (heightField[row + left] - heightField[row + right]) * strength;
            const ny = (heightField[up + x] - heightField[down + x]) * strength;
            const inverse = 1 / Math.sqrt(nx * nx + ny * ny + 1);
            const index = (row + x) * 4;
            normal[index] = (nx * inverse * 0.5 + 0.5) * 255;
            normal[index + 1] = (ny * inverse * 0.5 + 0.5) * 255;
            normal[index + 2] = (inverse * 0.5 + 0.5) * 255;
            normal[index + 3] = 255;
          }
        }
        if (band === bands - 1) {
          map.needsUpdate = true;
          field = null;
        }
      });
    }
    return map;
  };

  const register = (key: string, material: THREE.Material) => {
    table.set(key, material);
    built.push(material);
    return material;
  };

  const standard = (
    key: string,
    options: THREE.MeshStandardMaterialParameters,
    colour: THREE.ColorRepresentation,
  ) =>
    register(
      key,
      new THREE.MeshStandardMaterial({ color: colour, ...options }),
    ) as THREE.MeshStandardMaterial;

  // --- ground ---------------------------------------------------------------
  // A city street is an aged wearing course, 10-18 % and a neutral to faintly
  // warm grey (`textures::asphalt_texture`); fresh blue-black asphalt read navy.
  const asphaltMap = textureFor("ground/asphalt");
  applyAntiTiling(standard(
    "asphalt",
    {
      map: asphaltMap ?? undefined,
      normalMap: normalFor("ground/asphalt", 2.4) ?? undefined,
      roughness: 0.88,
      metalness: 0.0,
      // Wet-looking wheel tracks are a lower-roughness stripe, not a lighter
      // colour; the bake has already darkened them.
    },
    asphaltMap ? 0xffffff : 0x64625e,
  ), "asphalt");
  // Utility trench cuts follow the crown just 3 mm above the wearing course.
  // Keep them above asphalt but behind lane paint at grazing angles.
  applyAntiTiling(standard("asphalt.repair", {
    map: asphaltMap ?? undefined, roughness: 0.96,
    polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1,
  }, asphaltMap ? new THREE.Color(1.16, 1.13, 1.09) : 0x626264), "asphalt");
  // The shoulder / carriageway sweep wall: weathered, dustier than the road.
  standard("utility.cover", { roughness: 0.66, metalness: 0.36 }, 0x484742);
  standard("asphalt.pavement", { roughness: 0.95 }, 0x6f6c66);

  const pavingMap = textureFor("ground/paving");
  applyAntiTiling(standard(
    "sidewalk",
    {
      map: pavingMap ?? undefined,
      normalMap: normalFor("ground/paving", 1.6) ?? undefined,
      roughness: 0.9,
    },
    pavingMap ? 0xffffff : 0x6e6e68,
  ), "paving");
  applyAntiTiling(standard("parcel.paving", { map: pavingMap ?? undefined, roughness: 0.92 }, 0xffffff), "paving");
  // Big hard-standing by use (parcelGround.ts): a jointed concrete yard with
  // container stacks, an asphalt lot with oil and lane lines, a car park with
  // painted bays and parked cars. They take the world pattern, not the footway map.
  applyGroundKind(standard("parcel.yard", { roughness: 0.93 }, 0x8c877c), GROUND_KIND.yard);
  applyGroundKind(standard("parcel.lot", { roughness: 0.9 }, 0x62605c), GROUND_KIND.asphaltLot);
  applyGroundKind(standard("parcel.parking", { roughness: 0.9 }, 0x6f6d69), GROUND_KIND.carParkBase);
  // Kerb concrete: 25-35% reflectance, and a shade warmer than the asphalt it
  // sits beside, which is what makes a kerb line read at distance.
  // Kerb tops and dropped-kerb ramps lie a few millimetres over the footway
  // and the carriageway edge. A depth bias counted in depth steps (units, no
  // slope factor) keeps them in front at every zoom, as paint is kept; the
  // street layer's stacking test assumes these same biases.
  standard("kerb", { roughness: 0.86, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2 }, 0x8e8b82);

  // Yellow tactile pavers: the guiding strip down a footway and the warning
  // pavers at a dropped kerb, which lie a few millimetres proud (biased as kerbs are).
  standard("tactile.guide", { map: textureFor("tactile/guide") ?? undefined, normalMap: normalFor("tactile/guide", 2.0) ?? undefined, roughness: 0.8 }, 0xffffff);
  standard("tactile.warn", { map: textureFor("tactile/warn") ?? undefined, normalMap: normalFor("tactile/warn", 2.0) ?? undefined, roughness: 0.8, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2 }, 0xffffff);

  // Tree pits: a granite edge, a cast-iron grate over gravel, or a polished
  // dark granite planter. They lie a few millimetres over the footway.
  const pitBias = { polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2 };
  standard("treepit.edge", { roughness: 0.78, ...pitBias }, 0xa19e96);
  standard("treepit.grate", { roughness: 0.6, metalness: 0.25, ...pitBias }, 0x45463f);
  standard("treepit.gravel", { roughness: 1.0, ...pitBias }, 0xb9b4a9);
  standard("treepit.planter", { roughness: 0.35, metalness: 0.05 }, 0x4b4e50);

  const grassMap = textureFor("ground/grass");
  // Unallocated frontage between the parcel and the public footway.
  applyAntiTiling(standard("block.ground", {
    map: pavingMap ?? undefined, roughness: 0.94,
    polygonOffset: true, polygonOffsetFactor: 2, polygonOffsetUnits: 2,
  }, pavingMap ? 0xbdbbb5 : 0x898780), "paving");
  for (const key of ["parcel.green", "median.plant"]) {
    applyGrassFur(applyAntiTiling(standard(
      key,
      {
        map: grassMap ?? undefined,
        normalMap: normalFor("ground/grass", 1.2) ?? undefined,
        roughness: 0.95,
      },
      grassMap ? 0xffffff : 0x2e3a22,
    ), "grass") as THREE.MeshStandardMaterial);
  }
  {
    // Water is lit like a smooth dielectric and shaped by slow, long swell: a few
    // travelling waves perturb the *normal* only, so the surface stays flat. Each
    // wave is filtered by the pixel footprint of its own phase (a wave that
    // changes by more than a radian per pixel averages out, as it does for the
    // eye), and the whole ripple fades with distance and rises in roughness, so
    // from the air the river is a smooth sky reflection and not a field of
    // glints; near the bank it breaks up into the soft streaks a real river has.
    // Colour is in the vertex colours (depth, silt and turbidity, from the Rust
    // layer, which reads them from the terrain simulation).
    const water = standard(
      "water",
      { roughness: 0.2, metalness: 0.0, envMapIntensity: 0.45, vertexColors: true },
      0xffffff,
    );
    const waterTime = { value: 0 };
    water.userData.uTime = waterTime;
    water.onBeforeCompile = (shader) => {
      shader.uniforms.uWaterTime = waterTime;
      shader.vertexShader = shader.vertexShader
        .replace("#include <common>", "#include <common>\nvarying vec2 vWaterP;")
        .replace("#include <begin_vertex>", "#include <begin_vertex>\nvWaterP = position.xz;");
      shader.fragmentShader = shader.fragmentShader
        .replace(
          "#include <common>",
          `#include <common>
varying vec2 vWaterP;
uniform float uWaterTime;
float waterHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float waterNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(waterHash(i), waterHash(i + vec2(1.0, 0.0)), f.x),
             mix(waterHash(i + vec2(0.0, 1.0)), waterHash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// One travelling wave's slope, faded out once its phase aliases.
vec2 waterWave(vec2 p, vec2 dir, float k, float speed, float amp) {
  float phase = dot(p, dir) * k + uWaterTime * speed;
  float fw = max(abs(dFdx(phase)), abs(dFdy(phase)));
  float keep = 1.0 - smoothstep(0.7, 2.4, fw);
  return dir * (cos(phase) * amp * keep);
}`,
        )
        .replace(
          "#include <roughnessmap_fragment>",
          `#include <roughnessmap_fragment>
float waterDist = length(vViewPosition);
roughnessFactor = clamp(roughnessFactor + smoothstep(60.0, 700.0, waterDist) * 0.22, 0.0, 1.0);`,
        )
        .replace(
          "#include <normal_fragment_maps>",
          `#include <normal_fragment_maps>
{
  vec2 p = vWaterP;
  // Warp the lookup with low-frequency noise so no wave front is a straight,
  // grid-aligned line and the pattern does not repeat.
  p += 3.5 * (vec2(waterNoise(p * 0.031 + 3.1), waterNoise(p * 0.029 - 7.7)) - 0.5);
  vec2 g = vec2(0.0);
  g += waterWave(p, vec2(0.80, 0.60), 0.31, 0.62, 0.85);
  g += waterWave(p, vec2(-0.50, 0.86), 0.57, -0.83, 0.70);
  g += waterWave(p, vec2(0.96, -0.28), 0.93, 1.07, 0.48);
  g += waterWave(p, vec2(-0.31, -0.95), 1.61, -1.31, 0.30);
  g += waterWave(p, vec2(0.62, -0.78), 2.70, 1.67, 0.16);
  float far = 1.0 - smoothstep(120.0, 900.0, waterDist);
  vec3 gw = vec3(g.x, 0.0, g.y) * 0.032 * (0.25 + 0.75 * far);
  normal = normalize(normal - normalize(mat3(viewMatrix) * gw) * length(gw));
}`,
        );
    };
  }
  {
    // Banks of the river: vertex-coloured earth, grass, sand, mud and cobble,
    // broken up by weathering noise so a long slope is not one flat tone.
    patchWeathering(standard("bank.earth", { roughness: 0.96, side: THREE.DoubleSide, vertexColors: true }, 0xffffff), 0.5);
  }
  // Clipped hedge and topiary: small dense leaves (`foliage/hedge`), the hedge
  // strip and the instanced balls in one leaf.
  const hedgeMap = textureFor("foliage/hedge");
  for (const key of ["hedge", "hedge.clipped"]) {
    standard(
      key,
      { map: hedgeMap ?? undefined, normalMap: normalFor("foliage/hedge", 2.6) ?? undefined, roughness: 0.88, flatShading: false },
      hedgeMap ? 0xffffff : 0x2a4a1f,
    );
  }
  patchWeathering(standard("garden.stone", { roughness: 0.94 }, 0xbcb5a5), 0.43);
  standard("garden.spot", { roughness: 0.48, metalness: 0.6, vertexColors: true }, 0xffffff);
  standard("garden.metal", { roughness: 0.28, metalness: 0.63, vertexColors: true }, 0xffffff);
  // Bedding flowers in a median band, one colour to a street.
  for (const colour of ["red", "pink", "yellow"]) {
    const map = textureFor(`flowers/${colour}`);
    standard(`flowers/${colour}`, { map: map ?? undefined, normalMap: normalFor(`flowers/${colour}`, 1.8) ?? undefined, roughness: 0.8 }, map ? 0xffffff : 0x8a2a20);
  }
  standard("barrier.concrete", { roughness: 0.9 }, 0x9a988e);
  // Hot-dip galvanised steel: bright, but metallic, so it takes its colour from
  // the sky rather than from its own albedo.
  standard("rail.steel", { roughness: 0.42, metalness: 0.75, envMapIntensity: 0.9 }, 0x8f9498);
  patchWeathering(standard("bridge.concrete", { roughness: 0.88 }, 0x97958f), 0.55);
  // An expressway viaduct (高架) and its ramps: the pale fair-faced concrete of
  // the Shenzhen and Shanghai photographs, the fascia lighter than the soffit in
  // its shade (vertex colours), streaked where rain runs off the deck edge.
  patchWeathering(standard("viaduct.concrete", { roughness: 0.86, vertexColors: true }, 0xffffff), 0.7);
  // Sound barrier on a flyover past homes: tinted laminated glass in steel posts.
  standard(
    "viaduct.glass",
    {
      roughness: 0.12,
      metalness: 0.1,
      transparent: true,
      opacity: 0.42,
      depthWrite: false,
      side: THREE.DoubleSide,
      envMapIntensity: 1.2,
    },
    0x6fa9a2,
  );
  // The planted trough hung on a Guangzhou or Shenzhen parapet: bougainvillea
  // (簕杜鹃) over the edge, green with magenta in it (vertex colours).
  standard("viaduct.planter", { roughness: 0.9, vertexColors: true }, 0xffffff);
  patchWeathering(standard("bridge.stone", { roughness: 0.76, side: THREE.DoubleSide, vertexColors: true }, 0xffffff), 0.55);
  // Dressed river-wall stone and paving: vertex colours carry the wet base and coping.
  // The paving's slab texture, laid level on the walls and flat on the promenade.
  standard(
    "quay.stone",
    {
      map: pavingMap ?? undefined,
      normalMap: normalFor("ground/paving", 1.4) ?? undefined,
      roughness: 0.9,
      side: THREE.DoubleSide,
      vertexColors: true,
    },
    pavingMap ? 0xf2ece2 : 0xc4bcb0,
  );
  {
    // Foam: several stacked translucent white strips give a soft, fading edge.
    const foam = new THREE.MeshStandardMaterial({
      color: 0xeef4f2,
      roughness: 1,
      metalness: 0,
      transparent: true,
      opacity: 0.2,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      polygonOffsetUnits: -2,
    });
    register("water.foam", foam);
  }
  // The coloured topcoat on bridge girders is dielectric. Its linear
  // reflectance comes from bridge.rs, including the chosen paint colour.
  standard("bridge.steel", { roughness: 0.3, metalness: 0, side: THREE.DoubleSide, vertexColors: true }, 0xffffff);
  standard("wire", { roughness: 0.55, metalness: 0.3, side: THREE.DoubleSide }, 0x14161a);
  // Railway (docs/transport-infrastructure.md): crushed-stone ballast, concrete
  // sleepers and platforms, station walls, roofs and glass, and rolling stock.
  standard("rail.ballast", { roughness: 1.0 }, 0x7b776f);
  standard("rail.sleeper", { roughness: 0.9 }, 0x9b988f);
  standard("rail.platform", { roughness: 0.88, side: THREE.DoubleSide }, 0xb4b1a8);
  standard("station.wall", { roughness: 0.85 }, 0xcdc9bf);
  standard("station.roof", { roughness: 0.6, metalness: 0.2, side: THREE.DoubleSide }, 0xd3d6d8);
  standard("station.glass", { roughness: 0.1, metalness: 0.1, envMapIntensity: 1.2 }, 0x56788c);
  standard("train.body", { roughness: 0.32, metalness: 0.3, side: THREE.DoubleSide, vertexColors: true }, 0xffffff);
  standard("train.glass", { roughness: 0.08, metalness: 0.1, side: THREE.DoubleSide, envMapIntensity: 1.3 }, 0x151f27);
  standard("train.stripe", { roughness: 0.4, side: THREE.DoubleSide }, 0x1f4f9a);

  // One ribbon per connector. Fade both ends and feather each wheel path
  // independently so the existing asphalt grain shows through the rubber.
  register("road.wear", new THREE.ShaderMaterial({
    transparent: true, depthWrite: false, side: THREE.DoubleSide,
    vertexShader: `varying vec2 vTrack;
      void main(){vTrack=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.0);}`,
    fragmentShader: `varying vec2 vTrack;
      void main(){
        float d=abs(abs(vTrack.x-0.5)-0.30);
        float fade=smoothstep(0.0,0.18,min(vTrack.y,1.0-vTrack.y));
        float wear=(1.0-smoothstep(0.0,0.19,d))*fade;
        gl_FragColor=vec4(vec3(0.015),0.135*wear);
        #include <colorspace_fragment>
      }`,
  }));

  // --- road paint -----------------------------------------------------------
  /**
   * Paint is 55-70% reflectance — one of the brightest things in the scene — and
   * it is *retroreflective*, so it stays bright at a grazing angle where an
   * ordinary diffuse surface would vanish. A low roughness plus a small emissive
   * term reproduces that without pretending the paint emits light.
   *
   * `polygonOffset` pulls the paint toward the camera in depth rather than
   * lifting it physically, so a marking is millimetres above the asphalt instead
   * of a modelled slab that would catch a shadow and z-fight.
   */
  const paint = (key: string, colour: number, map: THREE.DataTexture | null, cutout = false) =>
    register(
      key,
      new THREE.MeshStandardMaterial({
        color: map ? 0xffffff : colour,
        map: map ?? undefined,
        alphaTest: cutout ? 0.5 : 0,
        transparent: false,
        roughness: 0.45,
        metalness: 0.0,
        emissive: new THREE.Color(map ? 0x000000 : colour).multiplyScalar(0.06),
        polygonOffset: true,
        polygonOffsetFactor: -4,
        polygonOffsetUnits: -4,
        envMapIntensity: 0.5,
      }),
    );
  // Chinese lane paint is a warm off-white, never pure white.
  paint("marking.white", 0xe8e6dc, null);
  // Chinese centre lines are a deep chrome yellow, not a pastel one.
  paint("marking.yellow", 0xd8a41c, null);
  for (const key of ["marking.crosswalk", "marking.dashed-3-5", "marking.dashed-6-9"]) {
    paint(key, 0xe8e6dc, textureFor(key.replace(".", "/")), true);
  }

  // --- buildings ------------------------------------------------------------
  const roofMap = textureFor("roof");
  standard(
    "roof",
    { map: roofMap ?? undefined, normalMap: normalFor("roof", 1.4) ?? undefined, roughness: 0.94 },
    roofMap ? 0xffffff : 0x6a6862,
  );
  // Farmland: every crop in its three looks, and the earth bund round a plot.
  // They are made on first use: most tiles have no fields, and a crop material
  // means three 512x512 textures and their normal maps held in memory.
  for (const crop of ["wheat", "rice", "rapeseed", "corn", "vegetables", "fallow", "orchard"]) {
    for (let variant = 0; variant < 3; variant += 1) {
      const key = `field/${crop}.${variant}`;
      lazy.set(key, () => {
        const map = textureFor(key);
        standard(
          key,
          { map: map ?? undefined, normalMap: normalFor(key, 1.6) ?? undefined, roughness: 0.96 },
          map ? 0xffffff : 0x6b6a3a,
        );
        // Made after the build's relief jobs were queued, so run its own now.
        while (pending.length > 0) (pending.shift() as () => void)();
      });
    }
  }
  standard("field.ridge", { roughness: 1 }, 0x6b5a3f);
  // Pitched roofs: clay tile, terracotta and painted steel sheet.
  for (const [key, roughness, metalness] of [
    ["roof.tile", 0.82, 0],
    ["roof.terracotta", 0.78, 0],
    ["roof.steel", 0.45, 0.35],
  ] as const) {
    const map = textureFor(key);
    standard(
      key,
      { map: map ?? undefined, normalMap: normalFor(key, 2.0) ?? undefined, roughness, metalness },
      map ? 0xffffff : 0x5a4a44,
    );
  }
  for (let index = 0; index < FACADE_COUNT; index += 1) {
    const key = `facade/${index.toString().padStart(2, "0")}`;
    const map = textureFor(key);
    // Tiles 8..15 are the curtain walls. Glass has a *low* albedo and is bright
    // only because it reflects the sky, so it gets low roughness, some metalness
    // and a strong environment term. Masonry stays rough and mostly diffuse.
    const glass = index >= 8 && index <= 15;
    standard(
      key,
      {
        map: map ?? undefined,
        // Without an environment map a metallic surface has nothing to
        // reflect and renders black, so glass stays mostly dielectric and
        // carries a faint self-lit sky tone in place of a reflection.
        roughness: glass ? 0.28 : 0.85,
        metalness: glass ? 0.1 : 0.0,
        envMapIntensity: glass ? 1.25 : 0.5,
        vertexColors: true,
      },
      map ? 0xffffff : 0xa8a49c,
    );
    if (!glass) patchWeathering(table.get(key) as THREE.MeshStandardMaterial);
    if (glass) {
      const material = table.get(key) as THREE.MeshStandardMaterial;
      // No env map in the harness, so glass is lit by a synthetic sky term: an
      // emission that follows the per-building tint (vertex colour), brightens
      // with height, varies floor by floor and rises at grazing angles
      // (Fresnel). It is masked to the glass pixels of the tile so mullions and
      // spandrels stay dark and keep the grid readable.
      material.onBeforeCompile = (shader) => {
        shader.vertexShader = shader.vertexShader
          .replace("#include <common>", "#include <common>\nvarying vec3 vGlassW;")
          .replace(
            "#include <begin_vertex>",
            "#include <begin_vertex>\nvGlassW = (modelMatrix * vec4(transformed, 1.0)).xyz;",
          );
        shader.fragmentShader = shader.fragmentShader
          .replace("#include <common>", "#include <common>\nvarying vec3 vGlassW;")
          .replace(
            "#include <emissivemap_fragment>",
            `#include <emissivemap_fragment>
{
  float lum = dot(diffuseColor.rgb, vec3(0.3, 0.55, 0.15));
  float glassMask = smoothstep(0.012, 0.03, lum) * (1.0 - smoothstep(0.12, 0.3, lum));
  float floorId = floor(vGlassW.y / 3.6);
  float h1 = fract(sin(floorId * 12.9898 + floor((vGlassW.x + vGlassW.z) / 27.0) * 78.233) * 43758.5453);
  float h2 = fract(sin(dot(vec2(floorId, floor((vGlassW.x + vGlassW.z) / 3.9)), vec2(127.1, 311.7))) * 43758.5453);
  float variation = 0.72 + 0.34 * h1 + 0.16 * h2;
  float sky = 0.75 + 0.5 * smoothstep(0.0, 140.0, vGlassW.y);
  vec3 tint = pow(vColor.rgb, vec3(1.6));
  float fres = pow(1.0 - clamp(abs(dot(normalize(vViewPosition), normal)), 0.0, 1.0), 2.5);
  totalEmissiveRadiance += vec3(0.78, 0.82, 0.86) * tint * glassMask * variation * sky * (0.13 + 0.30 * fres);
}`,
          );
      };
      material.needsUpdate = true;
    }
  }
  // The Chinese buildings: one procedural facade drawn from the elevation
  // table (see `facade.ts`), and the shop storey's baked run (`elevation.ts`).
  const facadeTable = sources.get("cnfacade/table");
  if (facadeTable) {
    const texture = facadeTableTexture(
      base64ToBytes(facadeTable.data),
      facadeTable.width,
      facadeTable.height,
    );
    builtTextures.push(texture);
    register("cnfacade", createFacadeMaterial(texture));
  }
  for (const source of textures) {
    if (!source.name.startsWith("cnshop/")) continue;
    const material = standard(
      source.name,
      { map: textureFor(source.name) ?? undefined, roughness: 0.85, metalness: 0, vertexColors: true },
      0xffffff,
    );
    patchElevationMaterial(material, "shop", source.tileWidthM);
  }
  // The render a residential block is painted in arrives as a vertex colour.
  patchWeathering(standard("cnres.paint", { roughness: 0.9, vertexColors: true }, 0xffffff));
  patchWeathering(standard("cnres.trim", { roughness: 0.6 }, 0xdadad5), 0.6);
  // Laminated balcony glass: a pale, smooth pane that reads by the sky it
  // reflects.  A dark pane reads as a solid black slab from the street.
  standard("cnres.glass", { roughness: 0.06, metalness: 0, envMapIntensity: 1.4 }, 0xa9bcc6);
  // Evacuated-tube solar collectors: blue-black glass tubes in a row.
  standard("solar.tubes", { roughness: 0.18, metalness: 0.2, envMapIntensity: 1.0 }, 0x1a2330);
  for (const kind of ["shop", "lobby", "home"]) {
    standard(`ground/${kind}`, { map: textureFor(`ground/${kind}`) ?? undefined, roughness: 0.72 }, 0xffffff);
  }
  // Backlit shop signage: emissive, because a lit sign is a light source.
  register(
    "sign/shop",
    new THREE.MeshStandardMaterial({
      map: textureFor("sign/shop") ?? undefined,
      roughness: 0.4,
      emissiveMap: textureFor("sign/shop") ?? undefined,
      emissive: 0xffffff,
      emissiveIntensity: 0.55,
    }),
  );
  // Shop boards, hanging signs, company lettering and the barber pole: canvas
  // sheets drawn from the manifest Rust ships (see `signs.ts`).
  {
    const manifest = sources.get("sign/manifest");
    const sheets = manifest ? buildSignTextures(base64ToBytes(manifest.data)) : null;
    if (sheets) {
      builtTextures.push(...([sheets.board, sheets.vert, sheets.crown, sheets.pole] as THREE.DataTexture[]));
      register(
        "sign/board",
        new THREE.MeshStandardMaterial({
          map: sheets.board,
          roughness: 0.45,
          emissiveMap: sheets.board,
          emissive: 0xffffff,
          emissiveIntensity: 0.22,
        }),
      );
      register(
        "sign/vert",
        new THREE.MeshStandardMaterial({
          map: sheets.vert,
          roughness: 0.5,
          emissiveMap: sheets.vert,
          emissive: 0xffffff,
          emissiveIntensity: 0.22,
          side: THREE.DoubleSide,
        }),
      );
      // Separate letters: cut out of the sheet, lit from within at night.
      register(
        "sign/crown",
        new THREE.MeshStandardMaterial({
          map: sheets.crown,
          alphaTest: 0.4,
          roughness: 0.35,
          metalness: 0.3,
          emissiveMap: sheets.crown,
          emissive: 0xffffff,
          emissiveIntensity: 0.3,
        }),
      );
      // The barber pole turns by scrolling its stripes (see `cityLayer.update`).
      const pole = register(
        "sign/pole",
        new THREE.MeshStandardMaterial({
          map: sheets.pole,
          roughness: 0.25,
          emissiveMap: sheets.pole,
          emissive: 0xffffff,
          emissiveIntensity: 0.35,
        }),
      );
      pole.userData.poleMap = sheets.pole;
    } else {
      for (const key of ["sign/board", "sign/vert", "sign/crown", "sign/pole"]) {
        standard(key, { roughness: 0.6 }, 0xcfcac0);
      }
    }
  }
  patchWeathering(standard("trim.light", { roughness: 0.72 }, 0x8e887c), 0.6);
  standard("trim.dark", { roughness: 0.45, metalness: 0.2 }, 0x2a2f34);
  standard("balcony.slab", { roughness: 0.82 }, 0x7e7a70);
  // Air-conditioner condensers: off-white plastic, and there are hundreds of
  // them on a Chinese residential block.
  patchWeathering(standard("metal.ac", { roughness: 0.5, metalness: 0.05 }, 0xb8b6ae), 0.5);
  standard("awning", { roughness: 0.55 }, 0x1c262c);
  patchWeathering(standard("wall.render", { roughness: 0.88 }, 0x9c968a));
  // Industrial sheds: profiled steel cladding tinted per shed, roller shutters
  // and polycarbonate skylight strips.
  const clad = standard("metal.clad", { roughness: 0.42, metalness: 0.3, vertexColors: true }, 0xffffff);
  patchCorrugation(clad, 0.25, 0.55, 0);
  patchWeathering(clad, 0.5);
  patchCorrugation(standard("metal.door", { roughness: 0.5, metalness: 0.35 }, 0x8f9396), 0.11, 0.6, 1);
  standard("roof.skylight", { roughness: 0.3, metalness: 0, emissive: 0x2a2f30 }, 0xc9d3d6);

  // --- street furniture and signals ----------------------------------------
  standard("pole.concrete", { roughness: 0.9 }, 0x807c74);
  standard("steel", { roughness: 0.38, metalness: 0.72, envMapIntensity: 0.9 }, 0x9aa0a6);
  for (const key of ["furniture/lamp", "furniture/lamp.double"]) {
    standard(key, { roughness: 0.42, metalness: 0.35, vertexColors: true }, 0xffffff);
  }
  // The ornamental lamp: dark painted cast metal, milk-glass buds, red silk.
  standard("furniture/lamp.deco", { roughness: 0.42, metalness: 0.55 }, 0x2c3133);
  standard("furniture/lamp.globe", { roughness: 0.2, emissive: 0xfff1d8, emissiveIntensity: 0.12 }, 0xf1efe8);
  standard("furniture/lantern", { roughness: 0.65, emissive: 0x3a0604, emissiveIntensity: 0.4 }, 0xb41e18);
  standard("furniture/pole", { roughness: 0.9 }, 0x807c74);
  standard("furniture/bollard", { roughness: 0.5, metalness: 0.2 }, 0xb8bcb6);
  standard("furniture/railing", { roughness: 0.45, metalness: 0.5 }, 0xa8adb0);
  standard("furniture/shelter", { roughness: 0.55, metalness: 0.25 }, 0x6e747a);
  // Chinese guide signs are blue with white text and a white border.
  standard("furniture/sign.guide", { roughness: 0.45 }, 0x0f4c96);
  standard("furniture/sign.crossing", { roughness: 0.45 }, 0x0f4c96);
  standard("furniture/sign.roundabout", { roughness: 0.45 }, 0x0f4c96);
  standard("furniture/sign.glyph", { roughness: 0.4 }, 0xf2f2ee);
  standard("signal.body", { roughness: 0.55, metalness: 0.35 }, 0x1a1e21);
  // Bike lanes and shoulders share the carriageway's world UVs. Keep
  // the aggregate continuous, with a dustier, less polished finish.
  applyAntiTiling(standard("asphalt.cycle", {
    map: asphaltMap ?? undefined,
    roughness: 0.96, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2,
  }, asphaltMap ? new THREE.Color(1.16, 1.14, 1.10) : 0x6c6964), "asphalt");
  // Street furniture. Values come from the scene layer that authors the
  // geometry, so the two cannot drift apart.
  standard("furniture/bin", { roughness: 0.6, metalness: 0.05 }, 0x9aa0a2);
  standard("furniture/kiosk", { roughness: 0.5, metalness: 0.2 }, 0x8a9096);
  // A sign gantry is galvanised steel carrying an enamelled blue board — the
  // colour the board is matters more than the steel, because the board is what
  // you read at 200 m.
  standard("furniture/gantry.steel", { roughness: 0.42, metalness: 0.7, envMapIntensity: 0.9 }, 0x9298a0);
  standard("furniture/gantry.board", { roughness: 0.4, metalness: 0.1 }, 0x0f4c96);
  // The generated cars: their materials are shared with the car harness.
  for (const [key, material] of carMaterials()) register(key, material);
  patchBark(standard("bark", { roughness: 0.95, vertexColors: true }, 0xffffff));

  // Foliage: alpha-cut, double-sided, tinted per instance and per vertex.
  // `side: DoubleSide` is required — a leaf card is a quad, and half of them face
  // away from the camera. Without it a canopy has holes in it.
  const leafMaterial = (
    key: string,
    cardName: string,
  ): THREE.MeshStandardMaterial => {
    const map = textureFor(cardName);
    return register(
      key,
      new THREE.MeshStandardMaterial({
        map: map ?? undefined,
        alphaTest: map ? 0.42 : 0,
        side: THREE.DoubleSide,
        vertexColors: true,
        roughness: 0.86,
        metalness: 0.0,
        // Leaves are thin and translucent: a little transmission is what
        // separates a lit canopy from a painted green sphere.
        emissive: 0x16240f, // sky-through-leaf lift so a canopy never renders black
      }),
    ) as THREE.MeshStandardMaterial;
  };
  // The generic card, used by anything that does not name a species.
  leafMaterial("leaf", "vegetation/leaf");

  const tuftMap = textureFor("vegetation/tuft");
  register(
    "tuft",
    new THREE.MeshStandardMaterial({
      map: tuftMap ?? undefined,
      alphaTest: tuftMap ? 0.45 : 0,
      side: THREE.DoubleSide,
      vertexColors: true,
      roughness: 0.92,
    }),
  );

  // Each lens colour is one draw. The per-instance mask gates emission
  // while the dark lens retains its own diffuse colour in daylight.
  const lamps: THREE.InstancedMesh[] = [];
  for (let aspect = 0; aspect < 3; aspect += 1) {
    const geometry = new THREE.SphereGeometry(0.17, 10, 8);
    const material = new THREE.MeshStandardMaterial({
      color: ASPECT_OFF[aspect],
      emissive: ASPECT_EMISSIVE[aspect],
      emissiveIntensity: 3.2,
      roughness: 0.25,
    });
    material.onBeforeCompile = (shader) => {
      shader.fragmentShader = shader.fragmentShader.replace(
        "#include <color_fragment>",
        "#ifdef USE_COLOR\n totalEmissiveRadiance *= vColor.r;\n#endif",
      );
    };
    built.push(material);
    const mesh = new THREE.InstancedMesh(
      geometry,
      material,
      Math.max(1, signalLampCapacity),
    );
    mesh.count = 0;
    mesh.frustumCulled = false;
    lamps.push(mesh);
  }

  return {
    get(key: string): THREE.Material {
      const make = lazy.get(key);
      if (make && !table.has(key)) {
        lazy.delete(key);
        make();
      }
      const found = table.get(key);
      if (found) return found;
      // A design variant of a prototype (`car/body~3`, see the generator's
      // `car_key`) is the same material as the plain one.
      const tilde = key.indexOf("~");
      if (tilde >= 0) return this.get(key.slice(0, tilde) + key.slice(tilde).replace(/^~\d+/, ""));

      /**
       * A prototype's parts are keyed `<instance-list-key>#<part>`, so a tree
       * reads `tree/cong-shu/0#bark` and `tree/cong-shu/0#leaf`.
       *
       * The species is the segment after the prototype family and it selects the
       * leaf card, `vegetation/leaf/<species>`. Matching on a `leaf/` prefix
       * instead was simply wrong, and it rendered a magenta canopy for every tree
       * in the city, because the real keys start with `tree/`.
       */
      const hash = key.indexOf("#");
      if (hash > 0) {
        const segments = key.slice(0, hash).split("/");
        const part = key.slice(hash + 1);
        const species = segments.length >= 2 ? segments[1] : "";
        if (part === "leaf") {
          const card = textureFor(`vegetation/leaf/${species}`);
          if (card) return leafMaterial(key, `vegetation/leaf/${species}`);
        }
        if (part === "mass") {
          return register(
            key,
            new THREE.MeshStandardMaterial({
              color: 0xffffff,
              roughness: 1,
              metalness: 0,
              vertexColors: true,
              emissive: 0x16240f,
              emissiveIntensity: 0.5,
              // Far-LOD shell only: dithered cross-fade driven by
              // cityLayer.update (opacity 0 close up, 1 beyond ~300 m).
              alphaHash: true,
              opacity: 1,
            }),
          );
        }
        if (part === "bark") {
          // Bark is per species as well — a plum's near-black fissured bark and a
          // plane tree's pale mottled bark are not one material — and the tint
          // arrives per instance through the vertex colour.
          return register(
            key,
            new THREE.MeshStandardMaterial({
              color: 0xffffff,
              roughness: 0.95,
              metalness: 0,
              flatShading: true,
              vertexColors: true,
            }),
          );
        }
      }

      missing.add(key);
      // Loud on purpose. A silent fallback to white is how the previous renderer
      // produced a city of white monoliths without anybody noticing.
      const fallback = new THREE.MeshBasicMaterial({ color: 0xff00ff });
      built.push(fallback);
      table.set(key, fallback);
      return fallback;
    },
    textures: builtTextures,
    lamps,
    missing,
    uvMismatch,
    pending,
    dispose() {
      for (const material of built) material.dispose();
      for (const texture of builtTextures) texture.dispose();
      for (const key of held) {
        const entry = sharedTextures.get(key);
        if (!entry) continue;
        entry.refs -= 1;
        if (entry.refs <= 0) {
          entry.texture.dispose();
          sharedTextures.delete(key);
        }
      }
      held.length = 0;
      for (const lamp of lamps) {
        lamp.dispose();
        lamp.geometry.dispose();
      }
    },
  };
}

/**
 * One foliage card texture, for the occlusion pass's alpha discard.
 *
 * The species do not all share a card layout, but the occlusion test only has
 * to reject the empty corners of a quad, so any baked card's alpha is close
 * enough — the same trade the reference project makes.
 */
export function foliageMaskTexture(textures: SceneTexture[]): THREE.DataTexture | null {
  const source = textures.find((texture) => texture.name.startsWith("vegetation/leaf"));
  if (!source) return null;
  const texture = new THREE.DataTexture(
    base64ToBytes(source.data),
    source.width,
    source.height,
    THREE.RGBAFormat,
  );
  texture.magFilter = THREE.LinearFilter;
  // No mipmaps: the discard test has to see the real texel, or distant cards
  // fade to transparent in the G-buffer and stop occluding at all.
  texture.minFilter = THREE.LinearFilter;
  texture.generateMipmaps = false;
  texture.needsUpdate = true;
  return texture;
}

// --- scene assembly ---------------------------------------------------------

/**
 * One instance list, kept in a form the per-frame LOD can compact from: the
 * authoritative matrices (and tints) plus a bounding sphere per instance. The
 * mesh's own `instanceMatrix` holds only the *visible* subset, front-packed.
 */
export interface LodInstanceSet {
  mesh: THREE.InstancedMesh;
  /** Instance-list key, e.g. `tree/yang-shu/0` or `furniture/bin`. */
  key: string;
  /** Text after `#` in the material key: `mass`, `leaf`, `bark`, or empty. */
  part: string;
  count: number;
  /** `count * 16` column-major matrices. */
  matrices: Float32Array;
  /** `count * 3` tint, or null when the material ignores instance colour. */
  colors: Float32Array | null;
  /** `count * 4`: centre x, y, z (city-local metres) and radius. */
  bounds: Float32Array;
  /**
   * A very coarse stand-in used beyond the proxy distance. Present for tree
   * crowns, whose 1 280-triangle core costs far more than it can show from a
   * kilometre away.
   */
  far: THREE.InstancedMesh | null;
}

/** Everything the animation loop needs to touch after the first upload. */
export interface CityHandles {
  group: THREE.Group;
  materials: MaterialCatalogue;
  /** One instanced mesh per prototype, keyed by instance-list key. */
  instanced: Map<string, THREE.InstancedMesh>;
  /**
   * The decoded prototype behind each instance list: the geometry and
   * material the instanced meshes share. Read-only access for tools like the
   * component gallery that want to place *one* of something; the resources
   * stay owned (and disposed) by the handles.
   */
  prototypes: Map<string, { geometry: THREE.BufferGeometry; material: THREE.Material }>;
  /** The signal lens meshes, by aspect. */
  lamps: THREE.InstancedMesh[];
  vehicleCount: number;
  /** Static (non-instanced) draw pieces; large groups are split into grid cells. */
  statics: THREE.Mesh[];
  /** Instance lists a host can distance-cull; empty unless `BuildOptions.lod`. */
  lodSets: LodInstanceSet[];
  dispose(): void;
}

export interface BuildOptions {
  /**
   * Split every static group of at least `chunkMinTriangles` into square cells
   * of this many metres, so each cell has real bounds and the renderer can cull
   * (and skip in the shadow and occlusion passes) what is off screen. Zero keeps
   * groups whole.
   */
  chunkCellM?: number;
  chunkMinTriangles?: number;
  /** Keep per-instance source data and build far proxies for a host LOD. */
  lod?: boolean;
}

/** Raw typed arrays of one mesh, before they become a `BufferGeometry`. */
interface MeshArrays {
  positions: Float32Array;
  normals: Float32Array;
  uvs: Float32Array | null;
  colors: Uint8Array | null;
  indices: Uint32Array;
}

function payloadBytes(buffer: PayloadBuffer): number {
  if (typeof buffer !== "string") return buffer.byteLength;
  const padding = buffer.endsWith("==") ? 2 : buffer.endsWith("=") ? 1 : 0;
  return Math.floor((buffer.length * 3) / 4) - padding;
}

/**
 * Decode one mesh's buffers. A generator so the caller can spend a few
 * milliseconds per frame: each `atob` of a multi-megabyte attribute is its own
 * step.
 */
function* decodeMesh(mesh: SceneMesh, uvMismatch: Set<string>): Generator<void, MeshArrays> {
  const positions = decodeFloats(mesh.positions, mesh.vertexCount * 3);
  yield;
  let normals: Float32Array;
  if (mesh.normalsSnorm) {
    // Quantised on the wire: one signed byte per component.
    const raw = base64ToBytes(mesh.normals);
    const bytes = new Int8Array(raw.buffer, raw.byteOffset, mesh.vertexCount * 3);
    normals = new Float32Array(mesh.vertexCount * 3);
    for (let index = 0; index < normals.length; index += 1) {
      normals[index] = Math.max(-1, bytes[index] / 127);
    }
  } else {
    normals = decodeFloats(mesh.normals, mesh.vertexCount * 3);
  }
  yield;
  const colors = mesh.colors ? base64ToBytes(mesh.colors) : null;
  let uvs: Float32Array | null = null;
  if (mesh.uvs) {
    // In metres. The texture's `repeat` does the conversion.
    const expected = mesh.vertexCount * 2;
    /**
     * A short UV buffer is a scene-layer defect, not a rendering one.
     *
     * `MeshBuilder::quad_uv` pushes UVs unconditionally while `MeshBuilder::quad`
     * pushes them only when asked, so a material group that received both ends
     * up with fewer UVs than vertices — and the UVs that *are* present belong to
     * whichever quads happened to be emitted first. Reinterpreting the array
     * would smear one wall's texture across another.
     *
     * There is no way to recover which vertices are missing, so the honest
     * recovery is to drop UVs for the whole group: the surface renders
     * untextured, which is plainly wrong and therefore plainly visible, rather
     * than subtly wrong. And it is reported, so the caller finds out which
     * material is at fault instead of hunting a wall that looks striped.
     */
    const bytes = payloadBytes(mesh.uvs);
    if (Math.abs(bytes - expected * 4) > 2) {
      uvMismatch.add(
        `${mesh.material}: ${mesh.vertexCount} verts need ${expected * 4} B of UV, got ${bytes} B`,
      );
    } else {
      uvs = decodeFloats(mesh.uvs, expected);
    }
    yield;
  }
  const indices = decodeIndices(mesh.indices, mesh.triangleCount * 3);
  yield;
  return { positions, normals, uvs, colors, indices };
}

function geometryFromArrays(arrays: MeshArrays, mesh: SceneMesh): THREE.BufferGeometry {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(arrays.positions, 3));
  // Foliage is drawn from alpha-cut cards, and the occlusion pass needs to
  // know that per vertex: its G-buffer sees every quad as solid otherwise,
  // which turns each canopy into a self-occluding blob. `post.ts` patches its
  // override material to discard on this attribute; everything else omits it
  // and the attribute defaults to zero.
  if (mesh.alphaCutout && (mesh.material === "tuft" || mesh.material.startsWith("leaf"))) {
    geometry.setAttribute(
      "aLeafCard",
      new THREE.BufferAttribute(new Float32Array(arrays.positions.length / 3).fill(1), 1),
    );
  }
  geometry.setAttribute("normal", new THREE.BufferAttribute(arrays.normals, 3));
  if (arrays.colors) {
    // `u8` normalised: four bytes per vertex instead of twelve, and a facade
    // tint needs nowhere near eight bits of headroom to look right.
    geometry.setAttribute("color", new THREE.BufferAttribute(arrays.colors, 4, true));
  }
  if (!arrays.colors && (mesh.material === "furniture/lamp" || mesh.material === "furniture/lamp.double")) {
    // Older cached scenes did not assign a finish per face.
    const finish = new THREE.Color(0x74797c);
    const colors = new Float32Array(arrays.positions.length);
    for (let i = 0; i < colors.length; i += 3) finish.toArray(colors, i);
    geometry.setAttribute("color", new THREE.BufferAttribute(colors, 3));
  }
  if (arrays.uvs) geometry.setAttribute("uv", new THREE.BufferAttribute(arrays.uvs, 2));
  geometry.setIndex(new THREE.BufferAttribute(arrays.indices, 1));
  // The bounds matter: an instanced mesh is bounded by its geometry, and a
  // chunk is only cullable if its own box is tight.
  geometry.computeBoundingSphere();
  geometry.computeBoundingBox();
  return geometry;
}

/**
 * Split one mesh into square cells by triangle centroid. Yields once per cell so
 * a 400 000-vertex group never becomes one long task. Returns the original
 * arrays untouched when everything falls in a single cell.
 */
function* splitIntoCells(arrays: MeshArrays, cellM: number): Generator<void, MeshArrays[]> {
  const { positions, indices } = arrays;
  const triangles = indices.length / 3;
  const bins = new Map<number, number[]>();
  for (let t = 0; t < triangles; t += 1) {
    const a = indices[t * 3] * 3;
    const b = indices[t * 3 + 1] * 3;
    const c = indices[t * 3 + 2] * 3;
    const cx = Math.floor((positions[a] + positions[b] + positions[c]) / (3 * cellM));
    const cz = Math.floor((positions[a + 2] + positions[b + 2] + positions[c + 2]) / (3 * cellM));
    const key = (cx + 2048) * 4096 + (cz + 2048);
    let list = bins.get(key);
    if (!list) {
      list = [];
      bins.set(key, list);
    }
    list.push(t);
    if ((t & 0xffff) === 0xffff) yield;
  }
  yield;
  if (bins.size <= 1) return [arrays];
  const vertexCount = positions.length / 3;
  const remap = new Int32Array(vertexCount).fill(-1);
  const out: MeshArrays[] = [];
  for (const list of bins.values()) {
    const touched: number[] = [];
    const local = new Uint32Array(list.length * 3);
    let cursor = 0;
    for (const t of list) {
      for (let corner = 0; corner < 3; corner += 1) {
        const source = indices[t * 3 + corner];
        let mapped = remap[source];
        if (mapped < 0) {
          mapped = touched.length;
          remap[source] = mapped;
          touched.push(source);
        }
        local[cursor] = mapped;
        cursor += 1;
      }
    }
    const n = touched.length;
    const p = new Float32Array(n * 3);
    const nr = new Float32Array(n * 3);
    const uv = arrays.uvs ? new Float32Array(n * 2) : null;
    const col = arrays.colors ? new Uint8Array(n * 4) : null;
    for (let i = 0; i < n; i += 1) {
      const s = touched[i];
      p[i * 3] = positions[s * 3];
      p[i * 3 + 1] = positions[s * 3 + 1];
      p[i * 3 + 2] = positions[s * 3 + 2];
      nr[i * 3] = arrays.normals[s * 3];
      nr[i * 3 + 1] = arrays.normals[s * 3 + 1];
      nr[i * 3 + 2] = arrays.normals[s * 3 + 2];
      if (uv && arrays.uvs) {
        uv[i * 2] = arrays.uvs[s * 2];
        uv[i * 2 + 1] = arrays.uvs[s * 2 + 1];
      }
      if (col && arrays.colors) {
        col[i * 4] = arrays.colors[s * 4];
        col[i * 4 + 1] = arrays.colors[s * 4 + 1];
        col[i * 4 + 2] = arrays.colors[s * 4 + 2];
        col[i * 4 + 3] = arrays.colors[s * 4 + 3];
      }
    }
    for (let i = 0; i < n; i += 1) remap[touched[i]] = -1;
    out.push({ positions: p, normals: nr, uvs: uv, colors: col, indices: local });
    yield;
  }
  return out;
}

/** A low-poly ellipsoid around a prototype's bounds, tinted like the prototype. */
function farProxyGeometry(
  source: THREE.BufferGeometry,
  arrays: MeshArrays,
): THREE.BufferGeometry {
  const box = source.boundingBox ?? new THREE.Box3().setFromBufferAttribute(source.attributes.position as THREE.BufferAttribute);
  const centre = box.getCenter(new THREE.Vector3());
  const size = box.getSize(new THREE.Vector3());
  const proxy = new THREE.IcosahedronGeometry(0.5, 1);
  proxy.scale(size.x, size.y, size.z);
  proxy.translate(centre.x, centre.y, centre.z);
  const vertices = proxy.attributes.position.count;
  if (arrays.uvs) proxy.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(vertices * 2), 2));
  if (arrays.colors) {
    // Mean of the prototype's vertex colours, so the stand-in matches its crown.
    let r = 0;
    let g = 0;
    let b = 0;
    const n = arrays.colors.length / 4;
    const stride = Math.max(1, Math.floor(n / 512));
    let taken = 0;
    for (let i = 0; i < n; i += stride) {
      r += arrays.colors[i * 4];
      g += arrays.colors[i * 4 + 1];
      b += arrays.colors[i * 4 + 2];
      taken += 1;
    }
    const mean = [Math.round(r / taken), Math.round(g / taken), Math.round(b / taken)];
    const colours = new Uint8Array(vertices * 4);
    for (let i = 0; i < vertices; i += 1) {
      colours[i * 4] = mean[0];
      colours[i * 4 + 1] = mean[1];
      colours[i * 4 + 2] = mean[2];
      colours[i * 4 + 3] = 255;
    }
    proxy.setAttribute("color", new THREE.BufferAttribute(colours, 4, true));
  }
  proxy.computeBoundingSphere();
  proxy.computeBoundingBox();
  return proxy;
}

/** A resumable build. Call `step` from the frame loop with a small budget. */
export interface CityBuild {
  readonly handles: CityHandles;
  readonly done: boolean;
  /** 0..1, by mesh count. */
  readonly progress: number;
  /**
   * Run for about `budgetMs`, then return. True once everything is built.
   * A single step can overrun by the cost of one attribute decode.
   */
  step(budgetMs: number): boolean;
  /** Abandon a half-built city and free whatever was allocated. */
  cancel(): void;
}

/**
 * Begin uploading one city scene, resumably.
 *
 * Static groups become plain meshes. Groups that name an instance list become
 * `InstancedMesh`, which is the whole reason a city can have thousands of
 * leaf-detailed trees in a few dozen draw calls: the tree geometry is uploaded
 * once and the instance buffer positions it.
 *
 * Nothing is added to `handles.group` in a visible state until the host chooses
 * to mount the group; a host that mounts only after `done` never shows a
 * half-built city.
 */
/** Materials of the river's own surfaces: the valley the host's ground is cut for. */
const RIVER_SURFACES = new Set(["water", "bank.earth", "quay.stone"]);
/**
 * Render order a host gives its opaque ground (terrain, ground plane) so the
 * river valley can show through it: the ground draws first, the river's mask
 * clears depth under the valley, then the city draws over what is left.
 */
export const RIVER_GROUND_ORDER = -20;
let riverMask: THREE.ShaderMaterial | null = null;
function riverMaskMaterial(): THREE.ShaderMaterial {
  riverMask ??= new THREE.ShaderMaterial({
    vertexShader: "void main() { gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); gl_Position.z = gl_Position.w; }",
    fragmentShader: "void main() { gl_FragColor = vec4(0.0); }",
    colorWrite: false,
    depthWrite: true,
    depthTest: true,
    depthFunc: THREE.AlwaysDepth,
    side: THREE.DoubleSide,
  });
  return riverMask;
}

/** Set per-rig illumination in the standalone and streamed city views. */
export function setSignalLenses(handles: CityHandles, scene: CityScene): void {
  const transform = new THREE.Matrix4();
  const colour = new THREE.Color();
  // The phase array is indexed by rig, even when a head has several
  // lenses of one colour. Default to red when the phase is missing.
  for (const lamp of handles.lamps) {
    lamp.count = 0;
    lamp.userData.litCount = 0;
  }
  for (const [index, rig] of scene.signals.entries()) {
    const phase = scene.traffic.aspects[index] ?? 0;
    for (const lamp of rig.lamps) {
      const target = handles.lamps[lamp.aspect];
      if (!target || target.count >= target.instanceMatrix.count) {
        throw new Error(`Invalid signal lens or insufficient capacity for ${rig.id}, aspect ${lamp.aspect}`);
      }
      const lit = lamp.aspect === phase;
      target.setMatrixAt(target.count, transform.makeTranslation(...lamp.position));
      target.setColorAt(target.count, colour.setScalar(lit ? 1 : 0));
      target.count += 1;
      if (lit) target.userData.litCount += 1;
    }
  }
  for (const lamp of handles.lamps) {
    lamp.instanceMatrix.needsUpdate = true;
    if (lamp.instanceColor) lamp.instanceColor.needsUpdate = true;
  }
}

export function beginCityBuild(
  scene: CityScene,
  materials: MaterialCatalogue,
  options: BuildOptions = {},
): CityBuild {
  const group = new THREE.Group();
  group.name = "city";
  // Every GPU resource this build allocated. A `THREE.Mesh` does not implement
  // `dispose` — only its geometry does — so the list holds geometries and
  // instanced meshes explicitly rather than objects, which is what makes
  // teardown total.
  const ownedGeometries: THREE.BufferGeometry[] = [];
  const ownedInstanced: THREE.InstancedMesh[] = [];
  const instanced = new Map<string, THREE.InstancedMesh>();
  const prototypes = new Map<string, { geometry: THREE.BufferGeometry; material: THREE.Material }>();
  const statics: THREE.Mesh[] = [];
  const lodSets: LodInstanceSet[] = [];
  const chunkCell = options.chunkCellM ?? 0;
  const chunkMin = options.chunkMinTriangles ?? 6000;
  let finished = false;
  let cancelled = false;
  let meshesDone = 0;

  const dispose = () => {
    for (const mesh of ownedInstanced) mesh.dispose();
    for (const geometry of ownedGeometries) geometry.dispose();
    group.clear();
  };

  const handles: CityHandles = {
    group,
    materials,
    instanced,
    prototypes,
    lamps: materials.lamps,
    vehicleCount: scene.traffic.agents.length,
    statics,
    lodSets,
    dispose,
  };

  function* run(): Generator<void> {
    // Decode every instance list first: a prototype's geometry may be declared
    // before the list it draws, and the order in the payload is not a contract.
    const lists = new Map<string, { count: number; floats: Float32Array }>();
    for (const list of scene.instances) {
      lists.set(list.key, { count: list.count, floats: decodeFloats(list.data, list.count * 10) });
      yield;
    }

    // Deferred normal-map relief, one texture per step.
    while (materials.pending.length > 0) {
      (materials.pending.shift() as () => void)();
      yield;
    }

    const dummy = new THREE.Object3D();
    const colour = new THREE.Color();

    for (const mesh of scene.meshes) {
      meshesDone += 1;
      if (!mesh.vertexCount || !mesh.triangleCount) continue;
      const arrays = yield* decodeMesh(mesh, materials.uvMismatch);
      const material = materials.get(mesh.material);
      const instanceKey = mesh.instanceOf;

      if (instanceKey) {
        const list = lists.get(instanceKey);
        if (!list) {
          // Reported, not silently skipped: an instance list with no geometry is
          // a payload bug and the objects simply do not exist.
          materials.missing.add(`instance-list:${instanceKey}`);
          continue;
        }
        const geometry = geometryFromArrays(arrays, mesh);
        ownedGeometries.push(geometry);
        const target = new THREE.InstancedMesh(geometry, material, Math.max(1, list.count));
        target.name = `${instanceKey}`;
        target.count = list.count;
        target.castShadow = mesh.castShadow;
        target.receiveShadow = mesh.receiveShadow;
        const part = mesh.material.includes("#") ? mesh.material.split("#")[1] : "";
        target.userData.part = part;
        // A car takes its paint from the instance tint alone (`car/body` has
        // no vertex colours on purpose, see its material); three.js applies an
        // instance colour whether or not the material reads vertex colours.
        const tinted =
          Boolean((material as THREE.MeshStandardMaterial).vertexColors) || instanceKey.startsWith("car/");
        const floats = list.floats;
        const wantBounds = options.lod === true;
        const bounds = wantBounds ? new Float32Array(list.count * 4) : null;
        const sphere = geometry.boundingSphere as THREE.Sphere;
        const CHUNK = 4096;
        for (let start = 0; start < list.count; start += CHUNK) {
          const end = Math.min(list.count, start + CHUNK);
          for (let index = start; index < end; index += 1) {
            const base = index * 10;
            dummy.position.set(floats[base], floats[base + 1], floats[base + 2]);
            dummy.rotation.set(0, floats[base + 3], 0);
            dummy.scale.set(floats[base + 4], floats[base + 5], floats[base + 6]);
            dummy.updateMatrix();
            target.setMatrixAt(index, dummy.matrix);
            // The tenth slot onwards is the instance tint. Only write it when the
            // material actually reads vertex colours, or the attribute buffer is
            // allocated for nothing.
            if (tinted) {
              colour.setRGB(floats[base + 7], floats[base + 8], floats[base + 9]);
              target.setColorAt(index, colour);
            }
            if (bounds) {
              const maxScale = Math.max(floats[base + 4], floats[base + 5], floats[base + 6]);
              bounds[index * 4] = floats[base] + sphere.center.x * floats[base + 4];
              bounds[index * 4 + 1] = floats[base + 1] + sphere.center.y * floats[base + 5];
              bounds[index * 4 + 2] = floats[base + 2] + sphere.center.z * floats[base + 6];
              bounds[index * 4 + 3] = sphere.radius * maxScale;
            }
          }
          if (end < list.count) yield;
        }
        target.instanceMatrix.needsUpdate = true;
        if (target.instanceColor) target.instanceColor.needsUpdate = true;
        // Bounds from the real instance transforms, so off-screen trees are culled
        // (and skipped in the shadow pass) instead of drawn every frame.
        target.computeBoundingSphere();
        target.computeBoundingBox();
        instanced.set(instanceKey, target);
        prototypes.set(instanceKey, { geometry, material });
        ownedInstanced.push(target);
        group.add(target);
        if (bounds) {
          let far: THREE.InstancedMesh | null = null;
          if (part === "mass") {
            const proxy = farProxyGeometry(geometry, arrays);
            ownedGeometries.push(proxy);
            far = new THREE.InstancedMesh(proxy, material, Math.max(1, list.count));
            far.name = `${instanceKey}#far`;
            far.count = 0;
            far.castShadow = false;
            far.receiveShadow = mesh.receiveShadow;
            far.visible = false;
            ownedInstanced.push(far);
            group.add(far);
          }
          lodSets.push({
            mesh: target,
            key: instanceKey,
            part,
            count: list.count,
            matrices: (target.instanceMatrix.array as Float32Array).slice(0, list.count * 16),
            colors: target.instanceColor
              ? (target.instanceColor.array as Float32Array).slice(0, list.count * 3)
              : null,
            bounds,
            far,
          });
        }
        yield;
        continue;
      }

      const pieces = chunkCell > 0 && mesh.triangleCount >= chunkMin
        ? yield* splitIntoCells(arrays, chunkCell)
        : [arrays];
      for (const piece of pieces) {
        const geometry = geometryFromArrays(piece, mesh);
        const object = new THREE.Mesh(geometry, material);
        object.name = mesh.material;
        if (mesh.material === "road.wear" || mesh.material === "asphalt.repair") {
          object.userData.noOcclusion = true;
        }
        object.castShadow = mesh.castShadow;
        object.receiveShadow = mesh.receiveShadow;
        // Static geometry is not instanced, so its own bounds are correct.
        ownedGeometries.push(geometry);
        statics.push(object);
        group.add(object);
        if (RIVER_SURFACES.has(mesh.material)) {
          // The river lies in a valley below the host's ground: this resets the
          // depth in its footprint so the ground drawn before it (see
          // RIVER_GROUND_ORDER) does not hide the water and banks.
          const mask = new THREE.Mesh(geometry, riverMaskMaterial());
          mask.name = "river.mask";
          mask.renderOrder = RIVER_GROUND_ORDER + 5;
          mask.frustumCulled = object.frustumCulled;
          group.add(mask);
        }
        yield;
      }
    }
  }

  const generator = run();
  return {
    handles,
    get done() {
      return finished;
    },
    get progress() {
      return finished ? 1 : Math.min(0.99, meshesDone / Math.max(1, scene.meshes.length));
    },
    step(budgetMs: number): boolean {
      if (finished || cancelled) return finished;
      const deadline = performance.now() + budgetMs;
      for (;;) {
        const result = generator.next();
        if (result.done) {
          finished = true;
          return true;
        }
        if (performance.now() >= deadline) return false;
      }
    },
    cancel() {
      if (cancelled || finished) return;
      cancelled = true;
      generator.return(undefined);
      dispose();
    },
  };
}

/** Build a whole scene at once. Prefer `beginCityBuild` from a frame loop. */
export function buildCityScene(scene: CityScene, materials: MaterialCatalogue, options: BuildOptions = {}): CityHandles {
  const build = beginCityBuild(scene, materials, options);
  build.step(Number.POSITIVE_INFINITY);
  return build.handles;
}
