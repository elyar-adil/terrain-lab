import { useEffect, useRef, useState } from "react";
import { isConstrainedDevice, isSafeMode, markMountFinished, markMountStarted } from "../platform";
import * as THREE from "three";
import { cityQuality } from "../city/quality";
import { beginCityLayer, type CityLayer, type CityLayerBuild } from "../city/cityLayer";
import { CityTileStreamer, tileDebug } from "../city/cityTiles";
import { loadCityTile } from "../api";
import { buildCityMass, type CityMass } from "../city/cityMass";
import { createFramePerf, perfEnabled, perfTiming } from "../city/perf";
import { Roam } from "../city/roam";
import type { CityScene } from "../city/cityScene";
import { RIVER_GROUND_ORDER } from "../city/cityScene";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { EffectComposer } from "three/examples/jsm/postprocessing/EffectComposer.js";
import { RenderPass } from "three/examples/jsm/postprocessing/RenderPass.js";
import { OutputPass } from "three/examples/jsm/postprocessing/OutputPass.js";
import { GTAOPass } from "three/examples/jsm/postprocessing/GTAOPass.js";
import { UnrealBloomPass } from "three/examples/jsm/postprocessing/UnrealBloomPass.js";
import { offerFoliageMask, patchOcclusionFoliage, sanitizePass, skipFlaggedInOcclusion } from "../city/post";
import { patchTreeMaterial } from "../trees";
import { bakeSkyEnvironment } from "../city/sky";
import { createHorizonLand, extendRim } from "./horizonLand";
import { createAtmosphereFog, createAtmosphereSky, hazeCoefficient, installAtmosphere } from "./atmosphere";
import { createLensPass } from "./lensPass";
import { createStreetProbe } from "./streetProbe";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { buildFarTreeSet } from "./farTrees";
import { createGroundCover } from "./groundCover";
import { FARM_GLSL, FarmCrop, farmPlot } from "./farmland";
import type { Automation } from "../devAutomation";
import { buildAirport, buildRailLines, buildRailways } from "./transport3d";
import type { GenerationResult, SimulationConfig, UrbanBuilding, UrbanLane, UrbanPoint, UrbanRoad, VegetationPrototypePayload } from "../types";

function decodeHeights(base64: string): Float32Array {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return new Float32Array(bytes.buffer);
}

function decodeBytes(base64: string): Uint8Array {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}

const cloudVertexShader = `
  varying vec2 vUv;
  void main() {
    vUv = uv;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
  }
`;

const cloudFragmentShader = `
  precision highp float;
  varying vec2 vUv;
  uniform float uTime;
  uniform float uCoverage;
  uniform vec2 uWind;
  uniform vec3 uSunColor;
  uniform float uShadowMode;

  float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float fbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.55;
    mat2 rotation = mat2(0.82, -0.57, 0.57, 0.82);
    for (int i = 0; i < 6; i++) {
      value += noise(p) * amplitude;
      p = rotation * p * 2.03 + 9.17;
      amplitude *= 0.5;
    }
    return value;
  }
  void main() {
    vec2 drift = uWind * uTime;
    vec2 p = vUv * 4.2 + drift;
    float broad = fbm(p * 0.72);
    float detail = fbm(p * 2.1 + broad * 1.7);
    float field = broad * 0.72 + detail * 0.28;
    float threshold = mix(0.91, 0.43, uCoverage);
    float density = smoothstep(threshold, threshold + 0.16, field);
    density *= smoothstep(0.0, 0.10, vUv.x) * smoothstep(0.0, 0.10, vUv.y);
    density *= smoothstep(0.0, 0.10, 1.0 - vUv.x) * smoothstep(0.0, 0.10, 1.0 - vUv.y);
    float silver = smoothstep(threshold + 0.02, threshold + 0.19, fbm(p + vec2(-0.11, 0.08)));
    vec3 shadow = vec3(0.43, 0.49, 0.50);
    vec3 light = mix(vec3(0.88, 0.91, 0.90), uSunColor, 0.22);
    vec3 color = mix(shadow, light, 0.55 + silver * 0.45);
    if (uShadowMode > 0.5) {
      gl_FragColor = vec4(vec3(0.015, 0.025, 0.022), density * 0.34);
    } else {
      gl_FragColor = vec4(color, density * 0.76);
    }
  }
`;

// ---- 路口工坊天空移植:物理感穹顶 + 太阳圆盘 + FBM 漂移积云 ----
// About 31 degrees up: low enough that every spur and gully throws a readable
// shadow, high enough that a street is still lit.
// The sun the app starts with (azimuth 220, elevation 31; see DEFAULT_CONFIG).
// The scene's own sun comes from the configuration, inside mountTerrain.
const REFERENCE_SUN_ELEVATION = 31;
const waterVertexShader = `
  precision highp float;
  varying vec2 vUv;
  varying vec3 vWorldPosition;
  uniform float uTime;
  uniform float uMetresToScene;
  uniform vec2 uWind;
  uniform sampler2D uHydrologyMap;
  uniform sampler2D uFlowMap;
  #include <fog_pars_vertex>

  float vertexHash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float vertexNoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(vertexHash(i), vertexHash(i + vec2(1.0, 0.0)), f.x),
               mix(vertexHash(i + vec2(0.0, 1.0)), vertexHash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float vertexFbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.58;
    mat2 rotation = mat2(0.81, -0.59, 0.59, 0.81);
    for (int i = 0; i < 3; i++) {
      value += vertexNoise(p) * amplitude;
      p = rotation * p * 2.03 + vec2(5.7, -3.2);
      amplitude *= 0.47;
    }
    return value;
  }

  void main() {
    vUv = uv;
    vec4 hydrology = texture2D(uHydrologyMap, uv);
    float water = hydrology.r;
    float waterKind = hydrology.g;
    float flowStrength = hydrology.b;
    vec2 flowSample = texture2D(uFlowMap, uv).rg * 2.0 - 1.0;
    vec3 displaced = position;
    float ocean = smoothstep(0.72, 0.96, waterKind);
    float lake = smoothstep(0.26, 0.48, waterKind) * (1.0 - smoothstep(0.62, 0.82, waterKind));
    float river = 1.0 - smoothstep(0.18, 0.38, waterKind);
    vec2 wind = normalize(uWind + vec2(0.0001));
    vec2 flow = normalize(flowSample + vec2(0.0001));
    float oceanWave = (vertexFbm(displaced.xy * 6.5 + wind * uTime * 0.32) - 0.50) * 7.5;
    float lakeWave = (vertexFbm(displaced.xy * 13.0 + wind * uTime * 0.20 + vec2(9.0, 4.0)) - 0.50) * 0.42;
    vec2 channel = vec2(dot(displaced.xy, flow), dot(displaced.xy, vec2(-flow.y, flow.x)));
    float riverWave = (vertexFbm(channel * vec2(18.0, 38.0) + vec2(-uTime * (0.8 + flowStrength), 0.0)) - 0.50) * 0.16;
    displaced.z += water * uMetresToScene * (ocean * oceanWave + lake * lakeWave + river * riverWave);
    vec4 world = modelMatrix * vec4(displaced, 1.0);
    vWorldPosition = world.xyz;
    vec4 mvPosition = viewMatrix * world;
    gl_Position = projectionMatrix * mvPosition;
    #include <fog_vertex>
  }
`;

const waterFragmentShader = `
  precision highp float;
  varying vec2 vUv;
  varying vec3 vWorldPosition;
  uniform float uTime;
  uniform vec2 uWind;
  uniform vec3 uSunDirection;
  uniform sampler2D uHydrologyMap;
  uniform sampler2D uFlowMap;
  #include <fog_pars_fragment>

  float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
  }
  float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
  }
  float fbm(vec2 p) {
    float value = 0.0;
    float amplitude = 0.54;
    mat2 rotation = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
      value += noise(p) * amplitude;
      p = rotation * p * 2.07 + vec2(7.3, -4.1);
      amplitude *= 0.48;
    }
    return value;
  }
  float warpedSurface(vec2 p) {
    vec2 warp = vec2(fbm(p * 0.37 + vec2(11.2, -3.7)), fbm(p * 0.37 + vec2(-8.4, 6.1)));
    vec2 domain = p + (warp - 0.5) * 2.4;
    return fbm(domain) * 0.72 + fbm(domain * 2.73 + vec2(19.0, -13.0)) * 0.28;
  }
  float waterSurface(vec2 uv, float kind, vec2 wind, vec2 flow, float strength) {
    if (kind > 0.72) {
      return warpedSurface(uv * 22.0 + wind * uTime * 0.085);
    }
    if (kind > 0.24) {
      return warpedSurface(uv * 31.0 + wind * uTime * 0.045 + vec2(17.0, 9.0));
    }
    vec2 across = vec2(-flow.y, flow.x);
    vec2 channel = vec2(dot(uv, flow), dot(uv, across));
    return warpedSurface(channel * vec2(48.0, 96.0) + vec2(-uTime * (0.22 + strength * 0.34), 0.0));
  }

  void main() {
    vec4 hydrology = texture2D(uHydrologyMap, vUv);
    float water = hydrology.r;
    float waterKind = hydrology.g;
    float flowStrength = hydrology.b;
    vec2 flowSample = texture2D(uFlowMap, vUv).rg * 2.0 - 1.0;
    if (water < 0.16) discard;
    float ocean = smoothstep(0.72, 0.96, waterKind);
    float lake = smoothstep(0.26, 0.48, waterKind) * (1.0 - smoothstep(0.62, 0.82, waterKind));
    float river = 1.0 - smoothstep(0.18, 0.38, waterKind);
    vec2 wind = normalize(uWind + vec2(0.0001));
    vec2 flow = normalize(flowSample + vec2(0.0001));
    float footprint = max(length(fwidth(vUv)) * 1.5, 0.0012);
    float centre = waterSurface(vUv, waterKind, wind, flow, flowStrength);
    float sampleX = waterSurface(vUv + vec2(footprint, 0.0), waterKind, wind, flow, flowStrength);
    float sampleY = waterSurface(vUv + vec2(0.0, footprint), waterKind, wind, flow, flowStrength);
    float normalStrength = ocean * 0.00165 + lake * 0.0012 + river * (0.0009 + flowStrength * 0.0011);
    vec2 gradient = vec2(sampleX - centre, sampleY - centre) / footprint * normalStrength;
    vec3 normal = normalize(vec3(-gradient.x, 1.0, -gradient.y));
    vec3 viewDirection = isOrthographic ? vec3(0.0, 1.0, 0.0) : normalize(cameraPosition - vWorldPosition);
    // Water is a dark body under a mirror: what it shows is the sky in the
    // mirrored direction, more of it the more grazing the view (Fresnel), plus
    // the sun's glitter path. The sky comes from the same atmosphere as the dome.
    float facing = max(dot(normal, viewDirection), 0.0);
    float fresnel = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    vec3 mirrored = reflect(-viewDirection, normal);
    mirrored.y = abs(mirrored.y) + 0.02;
    #if defined( USE_FOG ) && ! defined( FOG_EXP2 )
      vec3 skyMirror = atmSky(normalize(mirrored), max(cameraPosition.y * fogNear, 2.0), fogFar);
      vec3 sunTint = atmSunTransmittance(fogFar);
    #else
      vec3 skyMirror = vec3(0.39, 0.53, 0.56);
      vec3 sunTint = vec3(1.0, 0.91, 0.72);
    #endif
    vec3 reflectedSun = reflect(-normalize(uSunDirection), normal);
    float sunFacing = max(dot(reflectedSun, viewDirection), 0.0);
    // Unresolved ripples spread the sun's image into a path; the far, grazing
    // part of it is the brightest thing in a landscape.
    float glitter = pow(sunFacing, 90.0) * 0.35 + pow(sunFacing, 900.0) * 6.0;
    vec3 body = vec3(0.018, 0.105, 0.135) * ocean
      + vec3(0.035, 0.145, 0.155) * lake
      + vec3(0.075, 0.175, 0.155) * river;
    vec3 base = body * (1.0 - fresnel) + skyMirror * fresnel * 0.92 + sunTint * glitter * (0.3 + 0.7 * fresnel);
    float edgeFoam = smoothstep(0.16, 0.42, water) * (1.0 - smoothstep(0.42, 0.72, water));
    float streamFoam = river * flowStrength * smoothstep(0.73, 0.92, centre);
    base = mix(base, vec3(0.72, 0.79, 0.75), edgeFoam * ocean * 0.38 + streamFoam * 0.14);
    float alpha = mix(mix(0.52, 0.86, river * smoothstep(0.2, 0.5, water)), 0.82, ocean) * smoothstep(0.12, 0.58, water);
    alpha = max(alpha, river * 0.9 * smoothstep(0.16, 0.42, water));
    gl_FragColor = vec4(base, alpha);
    #include <fog_fragment>
  }
`;

export function Terrain3D({ result, config, cameraMode, cityFocus, cityScene, onNeedCity, shot, onShotReady }: { result: GenerationResult; config: SimulationConfig; cameraMode: "3d" | "satellite"; cityFocus?: { xKm: number; yKm: number; spanKm: number; nonce: number; pitchDeg?: number; azimuthDeg?: number } | null; cityScene?: CityScene | null; onNeedCity?: (index: number | null) => void; shot?: Automation | null; onShotReady?: (detail: Record<string, unknown>) => void }) {
  const hostRef = useRef<HTMLDivElement>(null);
  // The metre-scale city lives inside this scene. The scene is built once per
  // terrain, so the loaded city and the request callback travel by ref.
  const cityMountRef = useRef<((scene: CityScene | null) => void) | null>(null);
  const cityLoadedRef = useRef<CityScene | null>(cityScene ?? null);
  cityLoadedRef.current = cityScene ?? null;
  const onNeedCityRef = useRef(onNeedCity);
  onNeedCityRef.current = onNeedCity;
  useEffect(() => {
    cityMountRef.current?.(cityScene ?? null);
  }, [cityScene]);
  // Camera jumps arrive as props; the render loop polls the ref so the heavy
  // scene is never rebuilt for a change of viewpoint.
  const cityFocusRef = useRef(cityFocus);
  cityFocusRef.current = cityFocus;
  // Dev-only automation (see src/devAutomation.ts): absent in normal use.
  const shotRef = useRef(shot);
  shotRef.current = shot;
  const onShotReadyRef = useRef(onShotReady);
  onShotReadyRef.current = onShotReady;

  const [mountError, setMountError] = useState<string | null>(null);
  const mountTerrain = (host: HTMLDivElement): (() => void) => {
    const scene = new THREE.Scene();
    // Sky and distance share one atmosphere (see atmosphere.ts): the fog chunks
    // become aerial perspective, and this Fog only carries its two parameters.
    // One sun for sky, air, shadows, water and light: the configured one. A low
    // sun is a different place: long shadows, warm light, and the haze toward it
    // lit gold (the atmosphere reddens it by the air it has crossed).
    const sunAzimuthRad = THREE.MathUtils.degToRad(config.sunAzimuth);
    const sunElevationRad = THREE.MathUtils.degToRad(THREE.MathUtils.clamp(config.sunElevation, 3, 85));
    const SUN_DIR = new THREE.Vector3(
      Math.sin(sunAzimuthRad) * Math.cos(sunElevationRad),
      Math.sin(sunElevationRad),
      Math.cos(sunAzimuthRad) * Math.cos(sunElevationRad),
    ).normalize();
    // Direct sunlight relative to the reference sun the light was balanced at.
    const sunThrough = (elevationRad: number) => {
      const y = Math.sin(elevationRad);
      const airmass = 1 / (y + 0.50572 * Math.pow(96.07995 - THREE.MathUtils.radToDeg(Math.acos(y)), -1.6364));
      const betaM = hazeCoefficient(config.haze);
      return [5.8e-6, 13.5e-6, 33.1e-6].map((betaR) => Math.exp(-(betaR * 8000 + betaM * 1300) * airmass));
    };
    const sunNow = sunThrough(sunElevationRad);
    const sunReference = sunThrough(THREE.MathUtils.degToRad(REFERENCE_SUN_ELEVATION));
    const sunRelative = sunNow.map((value, index) => value / sunReference[index]);
    const sunStrength = Math.max(...sunRelative);
    installAtmosphere(SUN_DIR);
    scene.fog = createAtmosphereFog(result.worldSizeKm * 1000 / 3.2, config.haze);

    const camera = cameraMode === "satellite"
      ? new THREE.OrthographicCamera(-1.7, 1.7, 1.7, -1.7, 0.000005, 30)
      : new THREE.PerspectiveCamera(42, 1, 0.000005, 30);
    if (cameraMode === "satellite") {
      camera.position.set(0, 5.2, 0.001);
      camera.up.set(0, 0, -1);
    } else {
      camera.position.set(3.15, 1.65, 3.15);
    }

    const renderer = new THREE.WebGLRenderer({ antialias: !isConstrainedDevice, powerPreference: "high-performance" });
    renderer.setPixelRatio(isConstrainedDevice ? 1 : Math.min(window.devicePixelRatio, 2));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    // 路口工坊移植:PCFSoft 阴影;太阳只随视野/时间低频刷新,不逐帧重绘。
    renderer.shadowMap.enabled = !isSafeMode;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.shadowMap.autoUpdate = false;
    renderer.toneMappingExposure = 1.08;
    host.appendChild(renderer.domElement);
    // What the device can actually do, checked before anything is allocated: the
    // scene needs WebGL2, textures as large as the grid, and half-float textures.
    const glCaps = renderer.capabilities;
    if (!glCaps.isWebGL2) throw new Error("此浏览器没有 WebGL2，无法绘制 3D 地形。");
    if (result.meshSize > glCaps.maxTextureSize) throw new Error(`此设备的最大纹理尺寸为 ${glCaps.maxTextureSize}，低于网格 ${result.meshSize}；请选择更小的网格。`);
    // Half-float render targets (sky bake, HDR post chain) are the usual gap on phones.
    const halfFloatTargets = renderer.extensions.has("EXT_color_buffer_float") || renderer.extensions.has("EXT_color_buffer_half_float");
    const lightRender = isConstrainedDevice || isSafeMode;
    // A lost context leaves a transparent canvas that reads as a white frame. Say
    // so, and prevent the default so the browser may restore it.
    renderer.domElement.addEventListener("webglcontextlost", (event) => {
      event.preventDefault();
      console.error("[webgl] context lost");
    });
    renderer.domElement.addEventListener("webglcontextrestored", () => console.warn("[webgl] context restored"));
    const framePerf = createFramePerf(renderer);

    // 路口工坊移植:写实天空穹顶(同一份材质烘成 PMREM 环境贴图,玻璃与
    // 水面反射真实天色),跟随相机的巨大球壳,renderOrder 最先绘制。
    let skyEnvironment: THREE.Texture | null = null;
    // On foot the environment is what is really round the eye (streetProbe.ts).
    const streetProbe = !lightRender && halfFloatTargets && new URLSearchParams(window.location.search).get("probe") !== "0"
      ? createStreetProbe(renderer, scene)
      : null;
    const { material: skyMaterial, uniforms: skyUniforms } = createAtmosphereSky(SUN_DIR, config.haze, config.cloudCoverage / 100);
    const skyDome = new THREE.Mesh(new THREE.SphereGeometry(9000, 48, 28), skyMaterial);
    skyDome.frustumCulled = false;
    skyDome.renderOrder = -100;
    scene.add(skyDome);
    // The lower half of the bake is the city floor, not more sky: with the dome's
    // own lower half every shaded wall was lit from below by blue sky.
    try {
      if (!halfFloatTargets && lightRender) throw new Error("no half-float render targets");
      skyUniforms.uAmbientBake.value = 1;
      scene.environment = bakeSkyEnvironment(renderer, skyMaterial);
      skyUniforms.uAmbientBake.value = 0;
      skyEnvironment = scene.environment;
    } catch (error) {
      // Without the baked sky the lights alone shade the scene.
      console.warn("[terrain3d] sky environment skipped", error);
      scene.environment = null;
    }
    // Shade is lit by sky and bounce alone. With environment 0.5, hemisphere 0.4
    // and fill 0.18 a sunlit wall was only 2.3 times its shaded side, where a clear
    // day gives 4 - 6 (skylight 15 - 25 % of the total); every frame looked hazy,
    // its darkest twentieth at 30-35 of 255 where photographs reach 20 - 40 and the
    // reference render 2. These bring the ratio to about 3.3.
    // The sky is now in the same units as the sun (atmosphere.ts), so the baked
    // environment is the skylight itself and needs no scaling down; the exposure
    // is a camera's for a sunlit landscape: white walls just under clipping.
    // The satellite sheet keeps the exposure its image was balanced at.
    scene.environmentIntensity = 1.0;
    renderer.toneMappingExposure = cameraMode === "satellite" ? 1.05 : 1.3;

    // 冷色补光:阴影面不全是黑的,带一点天光蓝。
    const fillLight = new THREE.DirectionalLight(0xd4def0, 0.1);
    fillLight.position.set(0.5, 0.4, 0.6);
    scene.add(fillLight);

    // 路口工坊移植:HDR 后处理链(4x MSAA)→ GTAO 接触阴影 → 轻 bloom →
    // OutputPass。GTAO 是照片感的地基:建筑根部、路缘、树干与地面接触处
    // 的阴影不是模型自带的,少了它所有物体都像悬浮。
    let composer: THREE.WebGLRenderer | { render: () => void } | null = null;
    let gtaoPassRef: { enabled: boolean } | null = null;
    let lens: ReturnType<typeof createLensPass> | null = null;
    // Objects the occlusion pass does not see. A forest crown is a mass of
    // interpenetrating leaf clumps, which GTAO reads as deep occlusion and
    // turned every tree black; left out of its G-buffer, a crown takes the
    // occlusion of the ground behind it, which is next to none, and keeps the
    // shading of its own clumps.
    const aoExcluded: THREE.Object3D[] = [];
    // `?ao=0` turns the occlusion pass off, for diagnosis.
    const aoOff = new URLSearchParams(window.location.search).get("ao") === "0";
    try {
      if (isConstrainedDevice || !halfFloatTargets || new URLSearchParams(window.location.search).get("post") === "0") throw new Error("post disabled for diagnosis");
      const composerTarget = new THREE.WebGLRenderTarget(2, 2, { type: THREE.HalfFloatType, samples: 4 });
      const post = new EffectComposer(renderer, composerTarget);
      post.setPixelRatio(renderer.getPixelRatio());
      const renderPass = new RenderPass(scene, camera);
      const gtaoPass = new GTAOPass(scene, camera, host.clientWidth || 2, host.clientHeight || 2);
      skipFlaggedInOcclusion(gtaoPass);
      gtaoPass.output = GTAOPass.OUTPUT.Default;
      gtaoPass.blendIntensity = 0.85;
      const aoScale = 3.2 / (result.worldSizeKm * 1000);
      gtaoPass.updateGtaoMaterial({
        radius: 0.8 * aoScale,
        distanceExponent: 1.1,
        thickness: 1.4 * aoScale,
        scale: 1.0,
        samples: 16,
      });
      gtaoPass.updatePdMaterial({ lumaPhi: 10, depthPhi: 2, normalPhi: 3, radius: 4, rings: 2, samples: 8 });
      // The same G-buffer lessons as the city viewer's chain: leaf cards are cut
      // to their leaves and grown trees are raised, or every crown occludes
      // itself to black.
      patchOcclusionFoliage(gtaoPass.normalMaterial);
      patchTreeMaterial(gtaoPass.normalMaterial, "normal");
      {
        type OverridePass = { _renderOverride: (...args: unknown[]) => void };
        const pass = gtaoPass as unknown as OverridePass;
        const renderOverride = pass._renderOverride.bind(gtaoPass);
        pass._renderOverride = (...args: unknown[]) => {
          const shown = aoExcluded.map((object) => object.visible);
          for (const object of aoExcluded) object.visible = false;
          renderOverride(...args);
          aoExcluded.forEach((object, index) => {
            object.visible = shown[index];
          });
        };
      }
      const bloomPass = new UnrealBloomPass(new THREE.Vector2(960, 540), 0.20, 0.6, 1.05);
      post.addPass(renderPass);
      post.addPass(gtaoPass);
      post.addPass(sanitizePass());
      post.addPass(bloomPass);
      post.addPass(new OutputPass());
      if (new URLSearchParams(window.location.search).get("lens") !== "0") {
        lens = createLensPass();
        post.addPass(lens.pass);
      }
      post.setSize(host.clientWidth || 2, host.clientHeight || 2);
      composer = post as unknown as THREE.WebGLRenderer;
      gtaoPassRef = gtaoPass;
    } catch {
      composer = null;
      gtaoPassRef = null;
    }

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.065;
    controls.zoomToCursor = true;
    controls.screenSpacePanning = true;
    controls.target.set(0, 0.055, 0);
    if (cameraMode === "satellite") {
      controls.enableRotate = false;
      controls.enablePan = true;
      controls.minZoom = 0.75;
      // Keep the camera continuous all the way down to a few centimetres. The
      // renderer streams the corresponding near-field LODs below, while the
      // baked surface remains the stable far-field representation. A large
      // finite value is preferable to an artificial "last zoom level":
      // OrbitControls still applies the same smooth exponential wheel motion.
      controls.maxZoom = 131_072;
    } else {
      // Replaced below with a real-metre value once the world scale is known.
      controls.minDistance = 0.00008;
      controls.maxDistance = 7.5;
      controls.maxPolarAngle = Math.PI * 0.495;
    }

    // The generator's outermost row is its drainage outlet, not ground: see extendRim.
    const heights = extendRim(decodeHeights(result.heightDataBase64), result.meshSize);
    const geometry = new THREE.PlaneGeometry(3.2, 3.2, result.meshSize - 1, result.meshSize - 1);
    const positions = geometry.attributes.position as THREE.BufferAttribute;
    {
      // The baked image carries the outlet row as a line of sea: the outer two
      // rings of vertices take the image from the ring inside them.
      const uv = geometry.attributes.uv as THREE.BufferAttribute;
      const size = result.meshSize;
      const inward = (i: number) => Math.min(size - 3, Math.max(2, i));
      for (let y = 0; y < size; y += 1) {
        for (let x = 0; x < size; x += 1) {
          if (x >= 2 && x < size - 2 && y >= 2 && y < size - 2) continue;
          uv.setXY(y * size + x, inward(x) / (size - 1), 1 - inward(y) / (size - 1));
        }
      }
    }
    const metresToScene = 3.2 / (result.worldSizeKm * 1000);
    const sceneToMetres = 1 / metresToScene;
    const terrainHalfExtent = 1.6;
    const terrainSampleMargin = 3.2 / Math.max(2, result.meshSize - 1) * 0.5;
    const minimumEyeClearance = 1.7 * metresToScene;
    const targetClearance = 0.35 * metresToScene;
    if (camera instanceof THREE.PerspectiveCamera) {
      // OrbitControls distances are scene units; deriving them from metres keeps
      // navigation identical for a 20 km tile and a 160 km tile.
      controls.minDistance = 1.2 * metresToScene;
      controls.maxDistance = Math.max(7.5, result.worldSizeKm * 1000 * metresToScene * 2.4);
    }
    // City sites come from terrain generation: the payload's heights are already
    // levelled under every settlement (with the blend back to natural relief) and
    // its vegetation-exclusion mask already cleared there, so the renderer only
    // reads the footprints, to anchor the near-field city.
    const citySites: { xKm: number; yKm: number; radiusM: number }[] = result.citySites ?? [];
    for (let index = 0; index < heights.length; index += 1) {
      const relativeElevation = Math.max(0, heights[index] - result.stats.minElevation);
      positions.setZ(index, relativeElevation * metresToScene);
    }
    positions.needsUpdate = true;
    geometry.computeVertexNormals();

    const texture = new THREE.TextureLoader().load(result.previewDataUrl);
    texture.colorSpace = THREE.SRGBColorSpace;
    texture.anisotropy = Math.min(lightRender ? 4 : 16, renderer.capabilities.getMaxAnisotropy());
    const terrainMaterial = new THREE.MeshStandardMaterial({ map: texture, roughness: 0.96, metalness: 0.0 });
    // The heightfield as a texture (metres above the lowest point, half float so
    // it filters everywhere). The fragment shader marches it along the sun
    // direction for cast shadows: a ridge shades the valley behind it at any
    // zoom, which a shadow map sized for the view cannot do for a whole world.
    const heightTexelData = new Uint16Array(heights.length);
    let tallestRelative = 1;
    for (let index = 0; index < heights.length; index += 1) {
      const relative = Math.max(0, heights[index] - result.stats.minElevation);
      tallestRelative = Math.max(tallestRelative, relative);
      heightTexelData[index] = THREE.DataUtils.toHalfFloat(relative);
    }
    const heightTexture = new THREE.DataTexture(heightTexelData, result.meshSize, result.meshSize, THREE.RedFormat, THREE.HalfFloatType);
    heightTexture.minFilter = THREE.LinearFilter;
    heightTexture.magFilter = THREE.LinearFilter;
    heightTexture.wrapS = heightTexture.wrapT = THREE.ClampToEdgeWrapping;
    heightTexture.generateMipmaps = false;
    heightTexture.needsUpdate = true;
    // Ground cover (forest, grass, snow, naturalness) the shader builds materials
    // from. Without it (older payloads) nothing is natural and the baked image rules.
    // Five cells deep here: the cliff down to the outlet made the cells above it "bare rock".
    const materialBytes = extendRim(result.materialDataBase64 ? decodeBytes(result.materialDataBase64) : new Uint8Array(result.meshSize * result.meshSize * 4), result.meshSize, 4, 5);
    const materialTexture = new THREE.DataTexture(materialBytes, result.meshSize, result.meshSize, THREE.RGBAFormat, THREE.UnsignedByteType);
    materialTexture.minFilter = THREE.LinearFilter;
    materialTexture.magFilter = THREE.LinearFilter;
    materialTexture.wrapS = materialTexture.wrapT = THREE.ClampToEdgeWrapping;
    materialTexture.generateMipmaps = false;
    materialTexture.needsUpdate = true;
    // Where the land is farmed, which the shader lays its field grid over.
    const farmTexture = new THREE.DataTexture(decodeBytes(result.cultivatedDataBase64), result.meshSize, result.meshSize, THREE.RedFormat, THREE.UnsignedByteType);
    farmTexture.minFilter = THREE.LinearFilter;
    farmTexture.magFilter = THREE.LinearFilter;
    farmTexture.wrapS = farmTexture.wrapT = THREE.ClampToEdgeWrapping;
    farmTexture.generateMipmaps = false;
    farmTexture.needsUpdate = true;
    const snowWindAngle = THREE.MathUtils.degToRad(config.windDirection);
    const terrainShadowUniforms = {
      uMaterialTex: { value: materialTexture },
      uDetailSeed: { value: config.seed >>> 0 },
      uFarmTex: { value: farmTexture },
      uWindDir: { value: new THREE.Vector2(Math.cos(snowWindAngle), Math.sin(snowWindAngle)) },
      uHeightTex: { value: heightTexture },
      uHeightN: { value: result.meshSize },
      uM2S: { value: metresToScene },
      uMaxHeightScene: { value: tallestRelative * metresToScene },
      uSunWorld: { value: SUN_DIR.clone() },
      uSunViewDir: { value: SUN_DIR.clone() },
    };
    // The satellite preview is one texel per ~40 m, so anything closer than a
    // few hundred metres is a blur. Detail is synthesised in the shader at four
    // scales in *world metres* and faded in by the camera's distance, so the
    // ground keeps grain (soil crumbs, grass tufts, field tone, patches) from
    // the whole-map view down to a footstep, with no extra texture memory.
    terrainMaterial.onBeforeCompile = (shader) => {
      shader.uniforms.uMetres = { value: sceneToMetres };
      Object.assign(shader.uniforms, terrainShadowUniforms);
      shader.vertexShader = shader.vertexShader
        .replace("#include <common>", "#include <common>\nvarying vec3 vDetailP;")
        .replace("#include <begin_vertex>", "#include <begin_vertex>\nvDetailP = (modelMatrix * vec4(position, 1.0)).xyz;");
      // Cast shadows from the heightfield, applied to the sun only (matched by
      // direction, so the fill light is untouched). It is the last RE_Direct call
      // in the chunk: point and spot lights come first.
      const directCall = "RE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );";
      const lightsChunk = THREE.ShaderChunk.lights_fragment_begin;
      const lastDirect = lightsChunk.lastIndexOf(directCall);
      const shadowedLights = lastDirect < 0
        ? lightsChunk
        : lightsChunk.slice(0, lastDirect)
          + "directLight.color *= mix(1.0, gSunLit, step(0.98, dot(directionalLight.direction, uSunViewDir)));\n\t\t"
          + lightsChunk.slice(lastDirect);
      shader.fragmentShader = shader.fragmentShader
        .replace("#include <lights_fragment_begin>", shadowedLights)
        .replace("#include <common>", `#include <common>
varying vec3 vDetailP;
uniform float uMetres;
// Integer lattice hashing avoids losing the fractional hash at kilometre scales.
uniform highp uint uDetailSeed;
float dHash(vec2 p) {
  uvec2 cell = uvec2(ivec2(p));
  uint h = (cell.x * 0x8da6b343u + cell.y * 0xd8163841u) ^ uDetailSeed;
  h ^= h >> 16u;
  h *= 0x7feb352du;
  h ^= h >> 15u;
  h *= 0x846ca68bu;
  return float((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}
float dNoise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(dHash(i), dHash(i + vec2(1, 0)), f.x), mix(dHash(i + vec2(0, 1)), dHash(i + vec2(1, 1)), f.x), f.y);
}
float dFbm(vec2 p) {
  mat2 turn = mat2(0.8, 0.6, -0.6, 0.8);
  vec2 q = turn * p;
  return 0.5 * dNoise(p) + 0.3 * dNoise(q * 2.13 + 7.1) + 0.2 * dNoise(turn * q * 4.37 + 3.7);
}
uniform sampler2D uFarmTex;
${FARM_GLSL}
// ---- eroded relief -------------------------------------------------------
// The mesh is one sample per ~150 m, so every ridge, gully and spur finer than
// that has to be synthesised. Gradient noise with analytic derivatives, folded
// into ridges, with each octave damped by the slope the previous ones built:
// flat ground between steep flanks stays smooth and the flanks themselves break
// into branching gullies, which is what water does and plain fbm does not.
vec2 eHash(vec2 p) {
  return vec2(dHash(p), dHash(p + vec2(317, -173))) * 2.0 - 1.0;
}
vec3 eNoise(vec2 x) {
  vec2 i = floor(x), f = fract(x);
  vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  vec2 du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  vec2 ga = eHash(i), gb = eHash(i + vec2(1.0, 0.0)), gc = eHash(i + vec2(0.0, 1.0)), gd = eHash(i + vec2(1.0, 1.0));
  float va = dot(ga, f), vb = dot(gb, f - vec2(1.0, 0.0)), vc = dot(gc, f - vec2(0.0, 1.0)), vd = dot(gd, f - vec2(1.0, 1.0));
  float k = va - vb - vc + vd;
  float v = va + u.x * (vb - va) + u.y * (vc - va) + u.x * u.y * k;
  vec2 d = ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd) + du * (u.yx * k + vec2(vb - va, vc - va));
  return vec3(v, d);
}
// x: relief height 0..1 (ridges high, gully floors low), yz: d(height in metres)/d(metre).
float gErodeH;
vec2 gErodeG;
uniform sampler2D uHeightTex;
uniform sampler2D uMaterialTex;
uniform vec2 uWindDir;
float gSnow = 0.0;
uniform float uHeightN;
uniform float uM2S;
uniform float uMaxHeightScene;
uniform vec3 uSunWorld;
uniform vec3 uSunViewDir;
float gSunLit = 1.0;
// Height (scene units) of the terrain at scene x/z, bilinear.
float terrainHeightScene(vec2 xz) {
  vec2 uv = ((xz + 1.6) / 3.2 * (uHeightN - 1.0) + 0.5) / uHeightN;
  return texture2D(uHeightTex, uv).r * uM2S;
}
// Wind-sculpted snow surface in metres: long drifts stretched along the wind,
// and finer ripples (sastrugi) that fade out with the pixel footprint.
float snowSurface(vec2 p, float foot) {
  vec2 w = uWindDir;
  vec2 pw = vec2(-w.y, w.x);
  vec2 q = vec2(dot(p, w) / 300.0, dot(p, pw) / 75.0);
  float drifts = dFbm(q) * 9.0 + dFbm(q * 3.3 + 5.0) * 2.4;
  float ripples = dNoise(vec2(dot(p, w) / 14.0, dot(p, pw) / 3.2) + 9.0) * 0.28 * (1.0 - smoothstep(0.8, 5.0, foot));
  return drifts + ripples;
}
// Soft cast shadow: march toward the sun and track how close the ray comes to
// the ground relative to how far it has travelled (a penumbra proportional to
// distance, as a real sun disc gives).
float sunVisibility(vec3 P) {
  float lit = 1.0;
  float stepM = 30.0;
  float t = 60.0;
  for (int i = 0; i < 36; i++) {
    vec3 q = P + uSunWorld * (t * uM2S);
    if (q.y > uMaxHeightScene || abs(q.x) > 1.6 || abs(q.z) > 1.6) break;
    // The mesh interpolates triangles while the texture interpolates bilinearly;
    // on a sharp crest they differ by tens of metres, so give the ray that much
    // slack or the ridge line shadows itself in dots.
    float clearance = q.y - terrainHeightScene(q.xz) + 14.0 * uM2S;
    lit = min(lit, clamp(clearance / (0.10 * t * uM2S) + 0.25, 0.0, 1.0));
    if (lit <= 0.0) break;
    t += stepM;
    stepM *= 1.13;
  }
  return lit * lit * (3.0 - 2.0 * lit);
}
void erodedRelief(vec2 p, float footprint, float amplitude) {
  float a = 0.0, b = 1.0, norm = 0.0;
  vec2 d = vec2(0.0), g = vec2(0.0);
  float f = 1.0 / 2400.0;
  mat2 m = mat2(0.8, -0.6, 0.6, 0.8);
  mat2 R = mat2(1.0, 0.0, 0.0, 1.0);
  vec2 q = p * f;
  for (int i = 0; i < 9; i++) {
    float lambda = 1.0 / f;
    float w = 1.0 - smoothstep(lambda * 0.08, lambda * 0.30, footprint);
    vec3 n = eNoise(q);
    float r = 1.0 - abs(n.x);
    vec2 dr = -sign(n.x) * n.yz;
    d += dr * 0.5;
    float damp = 1.0 / (1.0 + dot(d, d));
    a += b * w * r * damp;
    g += (transpose(R) * dr) * (b * w * f * damp);
    norm += b * damp;
    b *= 0.46;
    q = m * q * 2.0 + 17.3;
    R = m * R;
    f *= 2.0;
  }
  gErodeH = clamp(a / max(norm, 1e-4), 0.0, 1.0);
  gErodeG = g * amplitude;
}`)
        .replace("#include <map_fragment>", `#include <map_fragment>
{
  vec2 pm = vDetailP.xz * uMetres;
  float dm = length(vDetailP - cameraPosition) * uMetres;
  float w0 = 1.0 - smoothstep(6.0, 60.0, dm);
  float w1 = 1.0 - smoothstep(40.0, 320.0, dm);
  float w2 = 1.0 - smoothstep(250.0, 1800.0, dm);
  float w3 = 1.0 - smoothstep(1500.0, 12000.0, dm);
  float grain = dFbm(pm * 9.0) - 0.5;
  float tufts = dFbm(pm * 1.9) - 0.5;
  float blotch = dFbm(pm * 0.21) - 0.5;
  float region = dFbm(pm * 0.021) - 0.5;
  float tone = 1.0 + w0 * grain * 0.7 + w1 * tufts * 0.55 + w2 * blotch * 0.45 + w3 * region * 0.3;
  diffuseColor.rgb *= tone;
  // Warm the dry patches and cool the lush ones a little, as real fields do.
  diffuseColor.rgb += (w1 * tufts + w2 * blotch) * vec3(0.045, 0.03, -0.02);
  float blades = dNoise(vec2(pm.x * 38.0 + pm.y * 11.0, pm.y * 70.0)) * dNoise(pm * 23.0 + 9.0);
  diffuseColor.rgb *= 1.0 + w0 * (blades - 0.25) * 0.9;
  // Vegetated ground only (roads, water and city surfaces are baked into the
  // same texture and must not get grass grain or soil): greenness gate.
  float veg = smoothstep(-0.01, 0.05, diffuseColor.g - max(diffuseColor.r, diffuseColor.b));
  // Meadow clumps: dark hollows between tufts and pale dry stalks, at a scale that
  // survives out to a few hundred metres (the blade streaks above do not).
  float clump = dNoise(pm * 3.3) * 0.6 + dNoise(pm * 8.9 + 3.0) * 0.4;
  diffuseColor.rgb *= 1.0 + veg * w1 * (clump - 0.5) * 0.55;
  diffuseColor.rgb += veg * w1 * smoothstep(0.62, 0.86, clump) * vec3(0.06, 0.05, -0.01);
  // Bare soil in scuffs and worn patches, dry straw in broad drifts: without
  // them a field is one green from horizon to boots.
  float soilShape = dFbm(pm * 0.17 + 13.0) + 0.25 * dNoise(pm * 1.3);
  float soil = smoothstep(0.735, 0.80, soilShape) * veg * (1.0 - smoothstep(600.0, 3500.0, dm));
  vec3 soilColour = vec3(0.27, 0.19, 0.12) * (0.75 + 0.5 * dNoise(pm * 7.0 + 2.0));
  diffuseColor.rgb = mix(diffuseColor.rgb, soilColour, soil * 0.72);
  float straw = smoothstep(0.52, 0.74, dFbm(pm * 0.0125 + 5.0)) * veg;
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.32, 1.14, 0.62) + vec3(0.03, 0.02, 0.0), straw * (1.0 - smoothstep(3000.0, 14000.0, dm)) * 0.55);
  // Dark, wetter hollows where the ground gathers water.
  float wet = smoothstep(0.62, 0.80, dFbm(pm * 0.045 + 31.0)) * veg;
  diffuseColor.rgb *= 1.0 - wet * 0.22 * (1.0 - smoothstep(800.0, 6000.0, dm));
  // Eroded relief. Its strength follows the slope the mesh already has, so flat
  // ground stays flat and steep ground breaks into spurs and gullies. The height
  // and gradient are kept for the normal pass below.
  {
    vec3 wn = normalize(inverseTransformDirection(normalize(vNormal), viewMatrix));
    float slope = 1.0 - clamp(wn.y, 0.0, 1.0);
    float steep = smoothstep(0.06, 0.42, slope);
    erodedRelief(pm, dm * 0.0016, 380.0 * (0.12 + 1.9 * steep));
    float hn = smoothstep(0.18, 0.82, gErodeH);
    // ---- natural ground, built from cover and relief ----------------------
    // Colour is decided per pixel by what the ground is doing, not read from a
    // 78 m image: steep ground is bare rock banded by strata and cut by cracks,
    // scree gathers below it, soil and grass sit on the gentle ground, forest
    // follows the gully floors, and snow lies on benches and in gullies while
    // wind scours the ridges. The baked image supplies only the rock tint (the
    // lithology colour) and everything that is not natural: water, roads, fields.
    vec2 muv = ((vDetailP.xz + 1.6) / 3.2 * (uHeightN - 1.0) + 0.5) / uHeightN;
    vec4 ctrl = texture2D(uMaterialTex, muv);
    // Evaluate derivatives before non-uniform cover branches at shorelines.
    float altM = vDetailP.y * uMetres;
    float altStep = fwidth(altM);
    float pixelM = max(length(dFdx(pm)), length(dFdy(pm)));
    if (ctrl.a > 0.004) {
      vec3 nf = normalize(wn + vec3(-gErodeG.x, 0.0, -gErodeG.y));
      float sf = 1.0 - clamp(nf.y, 0.0, 1.0);
      float foot = max(pixelM, dm * 0.0016);
      float bl = max(dot(diffuseColor.rgb, vec3(0.299, 0.587, 0.114)), 0.05);
      vec3 tint = mix(vec3(1.0), diffuseColor.rgb / bl, 0.7);
      // Detail fades with the pixel footprint so far ground averages, not shimmers.
      float a1 = 1.0 - smoothstep(0.4, 1.6, foot);
      float a2 = 1.0 - smoothstep(2.0, 9.0, foot);
      float a3 = 1.0 - smoothstep(10.0, 45.0, foot);
      float warpS = dFbm(pm / 180.0);
      // A band is only drawn while a pixel spans well under its thickness; on a
      // cliff altitude changes fast across a pixel, so judge it by that, not by
      // distance, or the bands alias into stripes.

      float bandA = 1.0 - smoothstep(38.0 * 0.06, 38.0 * 0.28, altStep);
      float bandB = 1.0 - smoothstep(7.5 * 0.06, 7.5 * 0.28, altStep);
      // Beds of uneven thickness, dipping a few degrees and gently folded: evenly
      // spaced level bands read as scan lines, not as rock.
      float bedM = altM + dot(pm, vec2(0.052, 0.031)) + 60.0 * warpS;
      float strata = mix(0.5, dNoise(vec2(bedM / 30.0, 0.37)), bandA);
      float strataF = mix(0.5, dNoise(vec2(bedM / 5.0 + 3.0 * dFbm(pm / 40.0), 7.1)), bandB);
      float cr = abs(dNoise(pm / 7.0) - 0.5);
      float cracks = (1.0 - smoothstep(0.0, 0.05, cr)) * a1;
      float rockLum = 0.115 + 0.075 * strata * (0.4 + 0.6 * a3) + 0.040 * strataF * a2
        + 0.05 * (dFbm(pm / 23.0) - 0.5) * a2 + 0.05 * (dFbm(pm / 310.0) - 0.5);
      rockLum *= (1.0 - 0.45 * cracks) * (0.86 + 0.28 * hn);
      vec3 rock = tint * rockLum;
      vec3 soil = tint * 0.105 * (0.88 + 0.24 * dNoise(pm / 5.0) * a2 + 0.12 * (dFbm(pm / 90.0) - 0.5));
      vec3 scree = mix(rock, soil, 0.45) * (0.92 + 0.22 * dNoise(pm / 1.7) * a1);
      vec3 grass = vec3(0.075, 0.098, 0.034) * (0.72 + 0.55 * dFbm(pm / 36.0)) * (0.9 + 0.2 * dNoise(pm / 2.3) * a1);
      vec3 forest = vec3(0.028, 0.052, 0.024) * (0.62 + 0.75 * dNoise(pm / 9.0) * a2 + 0.3 * dFbm(pm / 260.0));
      // Old snow is grey-white, not paper: packed drifts, wind crust and a little
      // dust, in a cool tint that sky light turns bluer in shade.
      float packed = dFbm(vec2(dot(pm, uWindDir) / 420.0, dot(pm, vec2(-uWindDir.y, uWindDir.x)) / 90.0));
      float streak = dNoise(vec2(dot(pm, uWindDir) / 40.0, dot(pm, vec2(-uWindDir.y, uWindDir.x)) / 5.5)) * a2;
      vec3 snow = vec3(0.60, 0.635, 0.69) * (0.72 + 0.42 * packed + 0.10 * streak);

      // The gully pattern only means anything where the ground is sloped; on a
      // bench or a plateau it would imprint noise blotches on snow and grass.
      float hnm = mix(0.5, hn, smoothstep(0.03, 0.20, sf));
      float vegLimit = 1.0 - smoothstep(0.10, 0.24, sf);
      float rockW = smoothstep(0.15, 0.40, sf);
      float forestW = ctrl.r * vegLimit * mix(0.5, 1.0, 1.0 - hnm);
      float grassW = ctrl.g * vegLimit * mix(0.7, 1.0, 1.0 - hnm);
      float screeW = smoothstep(0.08, 0.15, sf) * (1.0 - smoothstep(0.24, 0.36, sf)) * (1.0 - 0.5 * hn) * (1.0 - ctrl.r);
      // Snow is a layer of varying depth, not a tint: it thins over ridges and
      // steep ground until rock shows through, in ragged islands and tongues.
      // From far enough that a pixel spans the patches, the snow line is an
      // average, not a scatter of white pixels.
      float a4 = 1.0 - smoothstep(25.0, 110.0, foot);
      float depthNoise = mix(dFbm(pm / 520.0), dFbm(pm / 130.0), a4) * 0.8 + dFbm(pm / 17.0) * 0.25 * a2;
      float depth = ctrl.b * (0.55 + depthNoise) + 0.30 * (1.0 - hnm) - 0.30;
      float snowW = smoothstep(0.26, 0.40, depth) * (1.0 - smoothstep(0.20, 0.46, sf));
      // Sheltered gullies retain moisture. Exposed, sparsely wooded slopes
      // carry dry grass, with broad patches visible beyond the tuft scale.
      float exposure = dot(nf.xz, normalize(vec2(0.4, 0.9)));
      float dry = smoothstep(0.36, 0.76, warpS + 0.22 * exposure
        + 0.32 * (hnm - 0.5) - 0.25 * ctrl.r + 0.16 * region * a3);
      grass = mix(grass, vec3(0.176, 0.139, 0.064) * (0.9 + 0.2 * warpS), dry * 0.78);
      forest *= mix(vec3(0.83, 0.95, 0.94), vec3(1.34, 1.10, 0.89), dry);
      soil *= 0.82 + 0.36 * dry;
      vec3 c = soil;
      c = mix(c, grass, grassW * (1.0 - rockW));
      c = mix(c, forest, forestW * (1.0 - rockW));
      c = mix(c, scree, screeW * 0.6);
      c = mix(c, rock, rockW);
      c = mix(c, snow, clamp(snowW, 0.0, 1.0));
      gSnow = clamp(snowW, 0.0, 1.0) * ctrl.a;
      diffuseColor.rgb = mix(diffuseColor.rgb, c, ctrl.a);
    }
    // Farmland: the field grid in place of the baked image's blotches, which
    // at one texel per 40 m are only patches of colour.
    float farm = smoothstep(0.07, 0.30, texture2D(uFarmTex, muv).r) * (1.0 - ctrl.a);
    if (farm > 0.004) {
      float footF = max(pixelM, 0.02);
      vec3 fc = farmColour(pm, footF);
      diffuseColor.rgb = mix(diffuseColor.rgb, fc * (0.94 + 0.12 * hn), farm);
    }
    // Contact shadow in gully floors and on the lee of spurs.
    diffuseColor.rgb *= mix(1.0, 0.55 + 0.65 * hn, 0.20 + 0.40 * steep);
    gSunLit = sunVisibility(vDetailP);
  }
}`)
        .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
{
  vec2 pb = vDetailP.xz * uMetres;
  float db = length(vDetailP - cameraPosition) * uMetres;
  float wb = 1.0 - smoothstep(4.0, 90.0, db);
  if (wb > 0.001) {
    float e = 0.02;
    float h0 = dFbm(pb * 14.0) + 0.6 * dNoise(pb * 45.0);
    float hx = dFbm((pb + vec2(e, 0.0)) * 14.0) + 0.6 * dNoise((pb + vec2(e, 0.0)) * 45.0);
    float hz = dFbm((pb + vec2(0.0, e)) * 14.0) + 0.6 * dNoise((pb + vec2(0.0, e)) * 45.0);
    vec3 g = mat3(viewMatrix) * vec3(-(hx - h0) / e, 0.0, -(hz - h0) / e) * 0.035 * wb;
    normal = normalize(normal + g);
  }
  // Mid- and macro-relief: hummocks a few metres across out to the middle
  // distance, and long swells beyond, tilted in world space like the crumb
  // relief above. Low sun on these is what stops distant ground from reading as
  // a lit flat sheet; both fade out only where the mesh's own relief takes over.
  float wmid = 1.0 - smoothstep(30.0, 1600.0, db);
  float wmac = 1.0 - smoothstep(400.0, 9000.0, db);
  if (wmid > 0.001 || wmac > 0.001) {
    float em = 0.6;
    float m0 = dFbm(pb * 0.31) + 0.5 * dNoise(pb * 0.9 + 4.0);
    float mx = dFbm((pb + vec2(em, 0.0)) * 0.31) + 0.5 * dNoise((pb + vec2(em, 0.0)) * 0.9 + 4.0);
    float mz = dFbm((pb + vec2(0.0, em)) * 0.31) + 0.5 * dNoise((pb + vec2(0.0, em)) * 0.9 + 4.0);
    float eM = 12.0;
    float b0 = dFbm(pb * 0.021 + 17.0);
    float bx = dFbm((pb + vec2(eM, 0.0)) * 0.021 + 17.0);
    float bz = dFbm((pb + vec2(0.0, eM)) * 0.021 + 17.0);
    vec3 gm = mat3(viewMatrix) * vec3(-(mx - m0) / em * 0.20 * wmid - (bx - b0) / eM * 2.6 * wmac, 0.0, -(mz - m0) / em * 0.20 * wmid - (bz - b0) / eM * 2.6 * wmac);
    normal = normalize(normal + gm);
  }
  normal = normalize(normal + mat3(viewMatrix) * vec3(-gErodeG.x, 0.0, -gErodeG.y));
  if (gSnow > 0.01) {
    vec2 ps = vDetailP.xz * uMetres;
    float fs = length(vDetailP - cameraPosition) * uMetres * 0.0016;
    float es = max(1.5, fs * 1.2);
    float s0 = snowSurface(ps, fs);
    float sx = snowSurface(ps + vec2(es, 0.0), fs);
    float sz = snowSurface(ps + vec2(0.0, es), fs);
    normal = normalize(normal + mat3(viewMatrix) * vec3(-(sx - s0) / es, 0.0, -(sz - s0) / es) * gSnow);
  }
}`);
    };
    const terrain = new THREE.Mesh(geometry, terrainMaterial);
    terrain.renderOrder = RIVER_GROUND_ORDER; // draws before the city river clears depth in its valley
    terrain.rotation.x = -Math.PI / 2;
    scene.add(terrain);
    // The country beyond the tile, out to the horizon (3D only: the satellite
    // view is a map sheet and ends where the data ends).

    const forestValues = decodeBytes(result.forestDataBase64);
    const vegetationExclusion = decodeBytes(result.vegetationExclusionDataBase64);
    // Forest prototypes come from Rust (`farTrees`, species records shared with
    // the city's near trees); regional stands use the few-dozen-triangle LOD.
    const regionalTreeCap = isSafeMode ? 0 : isConstrainedDevice ? 12_000 : 45_000;
    const regionalSet = buildFarTreeSet(result.farTrees, 2, metresToScene);
    const treeMaterial = regionalSet.material;
    const treeMatrices: THREE.Matrix4[] = [];
    const treeColors: THREE.Color[] = [];
    const treeSpecies: number[] = [];
    const hash01 = (x: number, y: number, salt: number) => {
      const value = Math.sin(x * 127.1 + y * 311.7 + salt * 74.7 + config.seed * 0.013) * 43758.5453;
      return value - Math.floor(value);
    };
    for (let y = 1; y + 1 < result.meshSize; y += 1) {
      for (let x = 1; x + 1 < result.meshSize; x += 1) {
        const index = y * result.meshSize + x;
        const density = forestValues[index] / 255;
        if (vegetationExclusion[index] > 32 || density < 0.38 || hash01(x, y, 1) > density * 0.62 || treeMatrices.length >= regionalTreeCap) continue;
        const jitterX = (hash01(x, y, 2) - 0.5) * 0.86;
        const jitterY = (hash01(x, y, 3) - 0.5) * 0.86;
        const worldX = -1.6 + (x + jitterX) / (result.meshSize - 1) * 3.2;
        const worldZ = -1.6 + (y + jitterY) / (result.meshSize - 1) * 3.2;
        const treeHeightScale = 0.68 + hash01(x, y, 4) * 0.72;
        const matrix = new THREE.Matrix4();
        matrix.compose(
          new THREE.Vector3(
            worldX,
            Math.max(0, heights[index] - result.stats.minElevation) * metresToScene,
            worldZ,
          ),
          new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), hash01(x, y, 5) * Math.PI * 2),
          new THREE.Vector3(0.75 + hash01(x, y, 6) * 0.55, treeHeightScale, 0.75 + hash01(x, y, 7) * 0.55),
        );
        treeMatrices.push(matrix);
        // Vertex colours carry the species' own reflectance; the instance colour
        // is only a per-tree value/hue tint around white.
        const tint = 0.80 + hash01(x, y, 9) * 0.36;
        treeColors.push(new THREE.Color(tint * (1 + (hash01(x, y, 8) - 0.5) * 0.10), tint, tint * (1 - (hash01(x, y, 8) - 0.5) * 0.10)));
        treeSpecies.push(Math.floor(hash01(x, y, 10) * regionalSet.geometries.length) % regionalSet.geometries.length);
      }
    }
    const trees = new THREE.Group();
    regionalSet.geometries.forEach((geometry, species) => {
      const members: number[] = [];
      treeSpecies.forEach((value, index) => { if (value === species) members.push(index); });
      if (!members.length) return;
      const mesh = new THREE.InstancedMesh(geometry, treeMaterial, members.length);
      members.forEach((source, slot) => {
        mesh.setMatrixAt(slot, treeMatrices[source]);
        mesh.setColorAt(slot, treeColors[source]);
      });
      mesh.instanceMatrix.needsUpdate = true;
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      trees.add(mesh);
    });
    scene.add(trees);
    aoExcluded.push(trees);

    // A whole-world tree mesh cannot retain real tree density over hundreds of
    // kilometres. These two instance layers act as a small vegetation clipmap:
    // the texture supplies the canopy at satellite scale, the mesh above marks
    // regional stands, and this local layer streams individual trees around the
    // camera target. World-aligned cells keep trees stable while panning.
    const detailTreeCapacity = isSafeMode ? 0 : isConstrainedDevice ? 6_000 : 32_000;
    // Two streamed LODs: about 600 triangles per tree while the patch is a few
    // hundred metres across, about 110 beyond that. Both share one material.
    const detailSets = [buildFarTreeSet(result.farTrees, 0, metresToScene), buildFarTreeSet(result.farTrees, 1, metresToScene)];
    const detailCrownMaterial = detailSets[1].material;
    detailSets[0].material.dispose();
    const detailMeshSets = detailSets.map((set) => set.geometries.map((geometry) => {
      const mesh = new THREE.InstancedMesh(geometry, detailCrownMaterial, detailTreeCapacity);
      mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
      mesh.count = 0;
      scene.add(mesh);
      return mesh;
    }));
    const detailMeshes = detailMeshSets.flat();
    aoExcluded.push(...detailMeshes);

    const sampleGrid = (values: ArrayLike<number>, worldX: number, worldZ: number) => {
      const gridX = THREE.MathUtils.clamp((worldX + 1.6) / 3.2 * (result.meshSize - 1), 0, result.meshSize - 1);
      const gridY = THREE.MathUtils.clamp((worldZ + 1.6) / 3.2 * (result.meshSize - 1), 0, result.meshSize - 1);
      const x0 = Math.floor(gridX);
      const y0 = Math.floor(gridY);
      const x1 = Math.min(result.meshSize - 1, x0 + 1);
      const y1 = Math.min(result.meshSize - 1, y0 + 1);
      const tx = gridX - x0;
      const ty = gridY - y0;
      const top = THREE.MathUtils.lerp(values[y0 * result.meshSize + x0], values[y0 * result.meshSize + x1], tx);
      const bottom = THREE.MathUtils.lerp(values[y1 * result.meshSize + x0], values[y1 * result.meshSize + x1], tx);
      return THREE.MathUtils.lerp(top, bottom, ty);
    };

    // Crop detail is streamed around the camera target. The terrain shader
    // paints the fields at every range; these meshes only exist where
    // individual rows and plants are large enough to contribute pixels.
    const cultivatedValues = decodeBytes(result.cultivatedDataBase64);
    // The near crops follow the shader's field grid (`farmland.ts`): what a
    // strip is painted as from afar is what grows in it up close.
    const cropOfFarm: Record<FarmCrop, number> = {
      [FarmCrop.Cotton]: 3,
      [FarmCrop.Maize]: 2,
      [FarmCrop.Wheat]: 1,
      [FarmCrop.Stubble]: 0,
      [FarmCrop.Soil]: 0,
      [FarmCrop.Alfalfa]: 3,
    };
    const cropAt = (worldX: number, worldZ: number) => {
      if (sampleGrid(cultivatedValues, worldX, worldZ) < 0.3 * 255) return 0;
      const plot = farmPlot(worldX / metresToScene, worldZ / metresToScene);
      return plot.margin ? 0 : cropOfFarm[plot.crop];
    };

    const cropRowCapacity = 14_000;
    const cropRowGeometry = new THREE.BoxGeometry(1, 1, 1);
    const cropRowMaterial = new THREE.MeshStandardMaterial({ color: 0xa7a844, roughness: 1.0 });
    const cropRows = new THREE.InstancedMesh(cropRowGeometry, cropRowMaterial, cropRowCapacity);
    cropRows.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
    cropRows.count = 0;
    cropRows.frustumCulled = false;
    scene.add(cropRows);

    const wheatCapacity = 30_000;
    const cornCapacity = 14_000;
    const grassCapacity = 24_000;
    const kernelCapacity = 6_000;
    const wheatStemGeometry = new THREE.CylinderGeometry(0.008 * metresToScene, 0.012 * metresToScene, 0.82 * metresToScene, 4);
    wheatStemGeometry.translate(0, 0.41 * metresToScene, 0);
    const wheatHeadGeometry = new THREE.CylinderGeometry(0.018 * metresToScene, 0.028 * metresToScene, 0.15 * metresToScene, 5);
    wheatHeadGeometry.translate(0, 0.88 * metresToScene, 0);
    const cornStemGeometry = new THREE.CylinderGeometry(0.018 * metresToScene, 0.028 * metresToScene, 2.05 * metresToScene, 5);
    cornStemGeometry.translate(0, 1.025 * metresToScene, 0);
    // Two crossed tapered triangles read as leaves without multiplying the
    // draw count per plant.
    const cornLeafGeometry = new THREE.BufferGeometry();
    cornLeafGeometry.setAttribute("position", new THREE.Float32BufferAttribute([
      0, 0.65, 0, 0.34, 0.98, 0.035, 0, 0.88, 0,
      0, 0.90, 0, -0.31, 1.28, -0.025, 0, 1.13, 0,
      0, 1.16, 0, 0.035, 1.52, 0.32, 0, 1.38, 0,
      0, 1.38, 0, -0.02, 1.73, -0.27, 0, 1.57, 0,
    ].map((value) => value * metresToScene), 3));
    cornLeafGeometry.computeVertexNormals();
    const cornCobGeometry = new THREE.CylinderGeometry(0.036 * metresToScene, 0.052 * metresToScene, 0.20 * metresToScene, 8);
    cornCobGeometry.translate(0.065 * metresToScene, 1.20 * metresToScene, 0);
    const kernelGeometry = new THREE.SphereGeometry(0.012 * metresToScene, 4, 3);
    const grassGeometry = new THREE.BufferGeometry();
    grassGeometry.setAttribute("position", new THREE.Float32BufferAttribute([
      -0.018, 0, 0, 0.018, 0, 0, 0, 0.42, 0,
      0, 0, -0.018, 0, 0, 0.018, 0, 0.42, 0,
    ].map((value) => value * metresToScene), 3));
    grassGeometry.computeVertexNormals();
    const wheatMaterial = new THREE.MeshStandardMaterial({ color: 0xb8a448, roughness: 0.96 });
    const wheatHeadMaterial = new THREE.MeshStandardMaterial({ color: 0xc8ad54, roughness: 0.91 });
    const cornMaterial = new THREE.MeshStandardMaterial({ color: 0x44762c, roughness: 0.96 });
    const cornLeafMaterial = new THREE.MeshStandardMaterial({ color: 0x3d762c, roughness: 0.98, side: THREE.DoubleSide });
    const cornCobMaterial = new THREE.MeshStandardMaterial({ color: 0xc6a529, roughness: 0.88 });
    const kernelMaterial = new THREE.MeshStandardMaterial({ color: 0xe5c340, roughness: 0.82 });
    const grassMaterial = new THREE.MeshStandardMaterial({ color: 0x698a3c, roughness: 1.0, side: THREE.DoubleSide });
    const wheatStems = new THREE.InstancedMesh(wheatStemGeometry, wheatMaterial, wheatCapacity);
    const wheatHeads = new THREE.InstancedMesh(wheatHeadGeometry, wheatHeadMaterial, wheatCapacity);
    const cornStems = new THREE.InstancedMesh(cornStemGeometry, cornMaterial, cornCapacity);
    const cornLeaves = new THREE.InstancedMesh(cornLeafGeometry, cornLeafMaterial, cornCapacity);
    const cornCobs = new THREE.InstancedMesh(cornCobGeometry, cornCobMaterial, cornCapacity);
    const cornKernels = new THREE.InstancedMesh(kernelGeometry, kernelMaterial, kernelCapacity);
    const grassBlades = new THREE.InstancedMesh(grassGeometry, grassMaterial, grassCapacity);
    const cropPlantMeshes = [grassBlades, wheatStems, wheatHeads, cornStems, cornLeaves, cornCobs, cornKernels];
    for (const mesh of cropPlantMeshes) {
      mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
      mesh.count = 0;
      mesh.frustumCulled = false;
      scene.add(mesh);
    }

    let cropDetailCentreX = Number.POSITIVE_INFINITY;
    let cropDetailCentreZ = Number.POSITIVE_INFINITY;
    let cropDetailRadiusMetres = 0;
    let cropDetailSpacingMetres = 0;
    const cropMatrix = new THREE.Matrix4();
    const cropQuaternion = new THREE.Quaternion();
    const cropPosition = new THREE.Vector3();
    const cropScale = new THREE.Vector3();
    const cropAxis = new THREE.Vector3(0, 1, 0);
    const updateCropDetail = (viewSpanScene: number, groundFootprintScale: number) => {
      const spanMetres = viewSpanScene / metresToScene * groundFootprintScale;
      const showPlants = spanMetres < 520;
      const wantedRadius = showPlants
        ? THREE.MathUtils.clamp(spanMetres * 0.62, 12, 230)
        : THREE.MathUtils.clamp(spanMetres * 0.58, 100, 1_150);
      const spacingMetres = showPlants
        ? (wantedRadius <= 24 ? 0.28 : wantedRadius <= 55 ? 0.55 : wantedRadius <= 120 ? 1.15 : 2.1)
        : (wantedRadius <= 320 ? 3.2 : wantedRadius <= 650 ? 5.5 : 9.0);
      const moveMetres = Math.hypot(controls.target.x - cropDetailCentreX, controls.target.z - cropDetailCentreZ) / metresToScene;
      const radiusChange = Math.abs(wantedRadius - cropDetailRadiusMetres) / Math.max(1, cropDetailRadiusMetres);
      if (moveMetres < spacingMetres * 3 && radiusChange < 0.12 && cropDetailSpacingMetres === spacingMetres) return;
      cropDetailCentreX = controls.target.x;
      cropDetailCentreZ = controls.target.z;
      cropDetailRadiusMetres = wantedRadius;
      cropDetailSpacingMetres = spacingMetres;
      const centreMetresX = (cropDetailCentreX + 1.6) / metresToScene;
      const centreMetresZ = (cropDetailCentreZ + 1.6) / metresToScene;
      let rowCount = 0;
      let grassCount = 0;
      let wheatCount = 0;
      let cornCount = 0;
      let kernelCount = 0;
      const minCellX = Math.floor((centreMetresX - wantedRadius) / spacingMetres);
      const maxCellX = Math.ceil((centreMetresX + wantedRadius) / spacingMetres);
      const minCellZ = Math.floor((centreMetresZ - wantedRadius) / spacingMetres);
      const maxCellZ = Math.ceil((centreMetresZ + wantedRadius) / spacingMetres);
      for (let cellZ = minCellZ; cellZ <= maxCellZ; cellZ += 1) {
        for (let cellX = minCellX; cellX <= maxCellX; cellX += 1) {
          const metresX = (cellX + 0.12 + hash01(cellX, cellZ, 72) * 0.76) * spacingMetres;
          const metresZ = (cellZ + 0.12 + hash01(cellX, cellZ, 73) * 0.76) * spacingMetres;
          const dx = metresX - centreMetresX;
          const dz = metresZ - centreMetresZ;
          if (dx * dx + dz * dz > wantedRadius * wantedRadius) continue;
          const worldX = -1.6 + metresX * metresToScene;
          const worldZ = -1.6 + metresZ * metresToScene;
          if (worldX <= -1.6 || worldX >= 1.6 || worldZ <= -1.6 || worldZ >= 1.6) continue;
          const crop = cropAt(worldX, worldZ);
          if (crop < 1 || crop > 3) continue;
          if (sampleGrid(vegetationExclusion, worldX, worldZ) > 48) continue;
          const terrainHeight = Math.max(0, sampleGrid(heights, worldX, worldZ) - result.stats.minElevation) * metresToScene;
          const rowAngle = farmPlot(worldX / metresToScene, worldZ / metresToScene).rowAngle;
          cropQuaternion.setFromAxisAngle(cropAxis, rowAngle + (hash01(cellX, cellZ, 75) - 0.5) * 0.035);

          if (!showPlants) {
            if (rowCount >= cropRowCapacity) continue;
            const segmentLength = spacingMetres * (2.2 + hash01(cellX, cellZ, 76) * 1.4);
            cropPosition.set(worldX, terrainHeight + (crop === 1 ? 0.34 : crop === 2 ? 0.72 : 0.18) * metresToScene, worldZ);
            cropScale.set(segmentLength * metresToScene, (crop === 1 ? 0.55 : crop === 2 ? 1.25 : 0.30) * metresToScene, 0.24 * metresToScene);
            cropMatrix.compose(cropPosition, cropQuaternion, cropScale);
            cropRows.setMatrixAt(rowCount, cropMatrix);
            cropRows.setColorAt(rowCount, new THREE.Color(crop === 1 ? 0xa9a143 : crop === 2 ? 0x4f7a2e : 0x71883c));
            rowCount += 1;
            continue;
          }

          const heightScale = 0.86 + hash01(cellX, cellZ, 77) * 0.26;
          const lean = (hash01(cellX, cellZ, 78) - 0.5) * 0.08;
          cropQuaternion.setFromEuler(new THREE.Euler(lean, rowAngle + hash01(cellX, cellZ, 79) * 0.12, lean * 0.6));
          cropPosition.set(worldX, terrainHeight, worldZ);
          cropScale.set(1, heightScale, 1);
          cropMatrix.compose(cropPosition, cropQuaternion, cropScale);
          if (crop === 3 && grassCount < grassCapacity) {
            grassBlades.setMatrixAt(grassCount, cropMatrix);
            grassBlades.setColorAt(grassCount, new THREE.Color().setHSL(
              0.22 + hash01(cellX, cellZ, 80) * 0.06,
              0.38,
              0.28 + hash01(cellX, cellZ, 81) * 0.12,
            ));
            grassCount += 1;
          } else if (crop === 1 && wheatCount < wheatCapacity) {
            wheatStems.setMatrixAt(wheatCount, cropMatrix);
            wheatHeads.setMatrixAt(wheatCount, cropMatrix);
            wheatCount += 1;
          } else if (crop === 2 && cornCount < cornCapacity) {
            cornStems.setMatrixAt(cornCount, cropMatrix);
            cornLeaves.setMatrixAt(cornCount, cropMatrix);
            cornCobs.setMatrixAt(cornCount, cropMatrix);
            // Individual kernels are reserved for the nearest fourteen metres;
            // farther away the faceted cob is the correct pixel-budget LOD.
            if (dx * dx + dz * dz < 14 * 14) {
              for (let kernel = 0; kernel < 12 && kernelCount < kernelCapacity; kernel += 1) {
                const ring = kernel % 6;
                const tier = Math.floor(kernel / 6);
                const angle = rowAngle + ring / 6 * Math.PI * 2;
                cropPosition.set(
                  worldX + Math.cos(angle) * 0.054 * metresToScene,
                  terrainHeight + (1.145 + tier * 0.07) * metresToScene * heightScale,
                  worldZ + Math.sin(angle) * 0.054 * metresToScene,
                );
                cropScale.set(0.78, 1.18, 0.78);
                cropMatrix.compose(cropPosition, cropQuaternion.identity(), cropScale);
                cornKernels.setMatrixAt(kernelCount, cropMatrix);
                kernelCount += 1;
              }
            }
            cornCount += 1;
          }
        }
      }
      cropRows.count = rowCount;
      grassBlades.count = grassCount;
      wheatStems.count = wheatCount;
      wheatHeads.count = wheatCount;
      cornStems.count = cornCount;
      cornLeaves.count = cornCount;
      cornCobs.count = cornCount;
      cornKernels.count = kernelCount;
      for (const mesh of [cropRows, ...cropPlantMeshes]) {
        mesh.instanceMatrix.needsUpdate = true;
        if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      }
    };
    const terrainHeightAt = (worldX: number, worldZ: number) => (
      Math.max(0, sampleGrid(heights, worldX, worldZ) - result.stats.minElevation) * metresToScene
    );

    // --- free-roam camera (walk / fly), an alternative to the orbit controls ---
    // R toggles it, G switches walk/fly while roaming; the buttons do the same.
    const roam = camera instanceof THREE.PerspectiveCamera
      ? new Roam({ camera, dom: renderer.domElement, groundHeight: terrainHeightAt, metresToScene, halfExtent: terrainHalfExtent })
      : null;
    const roamUi: { root: HTMLDivElement; roamButton: HTMLButtonElement; modeButton: HTMLButtonElement } | null = roam
      ? (() => {
          const root = document.createElement("div");
          root.style.cssText = "position:absolute;z-index:4;top:14px;right:14px;display:flex;gap:1px;"
            + "border:1px solid rgba(255,255,255,.16);background:rgba(9,13,11,.78);backdrop-filter:blur(14px)";
          const style = "padding:7px 10px;border:0;background:transparent;color:#9da8a3;font-size:11px;cursor:pointer";
          const roamButton = document.createElement("button");
          roamButton.style.cssText = style;
          const modeButton = document.createElement("button");
          modeButton.style.cssText = style;
          root.append(roamButton, modeButton);
          host.appendChild(root);
          return { root, roamButton, modeButton };
        })()
      : null;
    const refreshRoamUi = () => {
      if (!roam || !roamUi) return;
      roamUi.roamButton.textContent = roam.active ? "轨道视角 (R)" : "自由漫游 (R)";
      roamUi.roamButton.style.background = roam.active ? "var(--accent, #d7ff72)" : "transparent";
      roamUi.roamButton.style.color = roam.active ? "#11160f" : "#9da8a3";
      roamUi.modeButton.style.display = roam.active ? "" : "none";
      roamUi.modeButton.textContent = roam.walking ? "步行 → 飞行 (G)" : "飞行 → 步行 (G)";
    };
    let controlsRef: OrbitControls | null = null;
    const setRoam = (on: boolean) => {
      if (!roam || !controlsRef) return;
      if (on && !roam.active) {
        roam.enter(false);
        controlsRef.enabled = false;
      } else if (!on && roam.active) {
        roam.exit();
        controlsRef.enabled = true;
        controlsRef.target.copy(roam.groundTarget);
        controlsRef.update();
      }
      refreshRoamUi();
    };
    const onRoamKey = (event: KeyboardEvent) => {
      const element = event.target as HTMLElement | null;
      if (element && /^(INPUT|SELECT|TEXTAREA)$/.test(element.tagName)) return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.code === "KeyR") setRoam(!roam?.active);
      else if (event.code === "KeyG" && roam?.active) { roam.setWalking(!roam.walking); refreshRoamUi(); }
    };
    if (roam && roamUi) {
      controlsRef = controls;
      roamUi.roamButton.onclick = () => setRoam(!roam.active);
      roamUi.modeButton.onclick = () => { roam.setWalking(!roam.walking); refreshRoamUi(); };
      window.addEventListener("keydown", onRoamKey);
      refreshRoamUi();
    }

    // City generators provide real kilometre footprints and metre heights.
    // Build those exact polygons rather than scattering illustrative boxes.
    // Each style is merged into one draw call; geometry remains 1:1 because
    // horizontal coordinates and extrusion depth use the same conversion.
    const cityGroup = new THREE.Group();
    const buildingGeometries: THREE.BufferGeometry[] = [];
    const mergedBuildingGeometries: THREE.BufferGeometry[] = [];
    const cityFacadeTextures: THREE.DataTexture[] = [];
    const makeFacadeTexture = (base: [number, number, number], glass: [number, number, number], seed: number) => {
      const size = 128;
      const data = new Uint8Array(size * size * 4);
      for (let y = 0; y < size; y += 1) {
        for (let x = 0; x < size; x += 1) {
          const floorBand = y % 24;
          const bay = x % 18;
          const window = floorBand > 5 && floorBand < 18 && bay > 4 && bay < 14 && ((x + y + seed) % 11 !== 0);
          const mortar = floorBand === 0 || bay === 0;
          const noise = ((x * 17 + y * 31 + seed * 13) % 17) - 8;
          const i = (y * size + x) * 4;
          const source = window ? glass : base;
          data[i] = THREE.MathUtils.clamp(source[0] + noise + (mortar ? 7 : 0), 0, 255);
          data[i + 1] = THREE.MathUtils.clamp(source[1] + noise + (mortar ? 7 : 0), 0, 255);
          data[i + 2] = THREE.MathUtils.clamp(source[2] + noise + (mortar ? 7 : 0), 0, 255);
          data[i + 3] = 255;
        }
      }
      const texture = new THREE.DataTexture(data, size, size, THREE.RGBAFormat);
      texture.wrapS = THREE.RepeatWrapping;
      texture.wrapT = THREE.RepeatWrapping;
      texture.magFilter = THREE.LinearFilter;
      texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true;
      texture.colorSpace = THREE.SRGBColorSpace;
      texture.repeat.set(2.8, 3.8);
      texture.needsUpdate = true;
      cityFacadeTextures.push(texture);
      return texture;
    };
    // CPU-baked weathered textures from the Rust procedural kit carry the
    // grime, cracks and stains once for every surface; the local noise
    // generators remain as a fallback for older payloads.
    const bakedTextureCache = new Map<string, THREE.DataTexture>();
    const useBakedFacades = (result.materialTextures?.length ?? 0) > 0;
    const getBakedMaterialTexture = (name: string, repeat: [number, number], sink: THREE.DataTexture[]) => {
      if (!result.materialTextures?.length) return null;
      const cached = bakedTextureCache.get(`${name}|${repeat[0]}|${repeat[1]}`);
      if (cached) return cached;
      const payload = result.materialTextures.find((texture) => texture.name === name);
      if (!payload) return null;
      const binary = atob(payload.data);
      const bytes = new Uint8Array(binary.length);
      for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
      const texture = new THREE.DataTexture(bytes, payload.width, payload.height, THREE.RGBAFormat);
      texture.wrapS = THREE.RepeatWrapping;
      texture.wrapT = THREE.RepeatWrapping;
      texture.magFilter = THREE.LinearFilter;
      texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true;
      texture.colorSpace = THREE.SRGBColorSpace;
      texture.repeat.set(repeat[0], repeat[1]);
      texture.needsUpdate = true;
      bakedTextureCache.set(`${name}|${repeat[0]}|${repeat[1]}`, texture);
      sink.push(texture);
      return texture;
    };

    // One facade texture tile covers its designed real-world size (the
    // residential tile is 6 bays × 10 storeys ≈ 22 m × 30 m; the curtain
    // wall 8 bays × 6 storeys ≈ 43 m × 25 m), so metres-based UVs plus these
    // repeats reproduce the true floor and bay rhythm on every wall.
    const modernConcreteTexture = getBakedMaterialTexture("facade/residential", [1 / 22, 1 / 30], cityFacadeTextures)
      ?? makeFacadeTexture([144, 151, 150], [36, 66, 77], 3);
    const modernGlassTexture = getBakedMaterialTexture("facade/glass", [1 / 43, 1 / 25], cityFacadeTextures)
      ?? makeFacadeTexture([96, 122, 130], [18, 47, 59], 7);
    const modernStoneTexture = getBakedMaterialTexture("facade/stone", [1 / 7, 1 / 6], cityFacadeTextures)
      ?? makeFacadeTexture([177, 166, 144], [48, 66, 69], 11);
    const modernBrickTexture = getBakedMaterialTexture("facade/residential", [1 / 24, 1 / 32], cityFacadeTextures)
      ?? makeFacadeTexture([146, 108, 91], [42, 58, 63], 17);
    // 立面按 24 变体分桶合并;facadeMaterial 懒建,材质数组随用随增。
    const geometriesByStyle = new Map<string, THREE.BufferGeometry[]>();
    const facadeBucket = (variant: number) => {
      const key = `v${variant % FACADE_SPECS.length}`;
      let bucket = geometriesByStyle.get(key);
      if (!bucket) { bucket = []; geometriesByStyle.set(key, bucket); }
      return key;
    };
    const kilometreToScene = 1000 * metresToScene;
    const cityHalfExtentKm = result.worldSizeKm * 0.5;
    // ExtrudeGeometry's default UVs are in scene units, where a whole
    // 30 m wall spans ~0.002 UV — every building would sample a single
    // near-uniform texel and render as a flat colour block.  This generator
    // rewrites UVs in metres so one facade tile covers its real-world size
    // and the baked window/floor pattern tiles at true architectural rhythm.
    const metreUVGenerator = {
      generateTopUV() {
        // Roof triangles are pinned to an opaque wall texel below.
        return [new THREE.Vector2(), new THREE.Vector2(), new THREE.Vector2()];
      },
      generateSideWallUV(_geometry: THREE.ExtrudeGeometry, vertices: number[], indexA: number, indexB: number, indexC: number, indexD: number) {
        const a = indexA * 3, b = indexB * 3;
        const width = Math.hypot(vertices[b] - vertices[a], vertices[b + 1] - vertices[a + 1]) / metresToScene;
        // Fit complete bays to each edge, including diagonal courtyard walls.
        const span = Math.max(1, Math.round(width / 3)) * 3;
        const uv = (i: number, u: number) => new THREE.Vector2(u, vertices[i * 3 + 2] / metresToScene);
        return [uv(indexA, 0), uv(indexB, span), uv(indexC, span), uv(indexD, 0)];
      },
    };
    // Flat gravel-and-parapet roof tone, painted onto horizontal faces via
    // vertex colours so one facade material serves walls and caps alike.
    // Eight bays and twelve floors share one atlas per style.
    const bays = 8, rows = 12;
    const FACADE_SPECS: Array<{ base: number[]; window: number[]; cols: number; sill?: number; brick?: boolean; band?: boolean; glass?: boolean }> = [
      { base: [198, 188, 168], window: [96, 104, 112], cols: 2, sill: 0.34 },
      { base: [176, 179, 176], window: [88, 97, 106], cols: 2, sill: 0.32 },
      { base: [216, 211, 197], window: [112, 142, 154], cols: 3, sill: 0.28 },
      { base: [156, 100, 80], window: [64, 56, 54], cols: 2, sill: 0.36, brick: true },
      { base: [208, 196, 168], window: [98, 118, 128], cols: 3, sill: 0.3 },
      { base: [150, 151, 149], window: [80, 92, 100], cols: 4, sill: 0.24, band: true },
      { base: [190, 148, 120], window: [84, 90, 96], cols: 2, sill: 0.32 },
      { base: [132, 136, 142], window: [98, 130, 142], cols: 3, sill: 0.3 },
      { base: [76, 90, 100], window: [134, 170, 186], cols: 4, glass: true },
      { base: [66, 80, 88], window: [120, 160, 152], cols: 5, glass: true },
      { base: [90, 94, 106], window: [150, 152, 160], cols: 4, glass: true },
      { base: [112, 98, 90], window: [128, 150, 158], cols: 3, glass: true },
      { base: [58, 62, 70], window: [110, 150, 168], cols: 6, glass: true },
      { base: [168, 170, 172], window: [96, 118, 130], cols: 5, glass: true },
      { base: [122, 96, 72], window: [150, 138, 116], cols: 4, glass: true },
      { base: [70, 92, 96], window: [128, 164, 170], cols: 5, glass: true },
      { base: [214, 212, 206], window: [104, 116, 126], cols: 4, sill: 0.26 },
      { base: [142, 138, 130], window: [88, 96, 104], cols: 4, sill: 0.26, band: true },
      { base: [186, 172, 148], window: [96, 110, 118], cols: 3, sill: 0.3 },
      { base: [84, 86, 90], window: [118, 128, 136], cols: 5, sill: 0.22 },
      { base: [226, 222, 212], window: [100, 110, 118], cols: 2, sill: 0.4 },
      { base: [164, 132, 96], window: [76, 64, 54], cols: 2, sill: 0.36 },
      { base: [142, 74, 60], window: [70, 58, 52], cols: 2, sill: 0.36, brick: true },
      { base: [172, 178, 164], window: [92, 104, 110], cols: 3, sill: 0.34 },
    ];
    const facadeMaterialCache = new Map<number, THREE.MeshStandardMaterial>();
    const facadeVariants: THREE.MeshStandardMaterial[] = [];
    const facadeMaterial = (variant: number) => {
      const key = variant % FACADE_SPECS.length;
      const cached = facadeMaterialCache.get(key);
      if (cached) return cached;
      const spec = FACADE_SPECS[key];
      const width = bays * 32, height = rows * 32;
      const data = new Uint8Array(width * height * 4);
      let fstate = key * 131 + 17;
      const rand = () => {
        fstate = (fstate * 1664525 + 1013904223) >>> 0;
        return fstate / 4294967296;
      };
      const cellHash = (i: number, j: number) => {
        const s = Math.sin(i * 127.1 + j * 311.7 + key * 74.7) * 43758.5453;
        return s - Math.floor(s);
      };
      const rowStyle = (row: number) => cellHash(row * 7.3, key * 3.1);
      for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
        const v = (y + 0.5) / height;
        const u = (x + 0.5) / width;
        const row = Math.floor(v * rows);
        const f = v * rows - row;
        const col = Math.floor(u * bays * spec.cols);
        const cf = u * bays * spec.cols - col;
        const style = rowStyle(row);
        const wTop = 0.8 + (style - 0.5) * 0.14;
        const wBot = spec.glass ? 0.1 : Math.max(0.26, 0.32 + (spec.sill ?? 0.3) * 0.4 - (style - 0.5) * 0.18);
        const mullion = spec.glass && cf > 0.92;
        let color: number[];
        if (cf < (spec.glass ? 0.92 : 0.6) && f > wBot && f < wTop && !mullion) {
          const h = cellHash(col + key * 31, row * 17.3 + Math.floor(key * 5.7));
          const blind = cellHash(col + 71, row + 43);
          const sheen = blind > 0.66 && f > wTop - (blind - 0.66) ? 34 : 14 * (f - wBot);
          color = spec.window.map((c) => c * (0.5 + h * 0.85) + sheen + (rand() - 0.5) * 8);
        } else if (f > 0.9 || f < 0.08) {
          color = spec.base.map((c) => c * 0.55 + 8);
        } else if (mullion) {
          color = spec.base.map((c) => c * 0.45);
        } else {
          color = spec.base.map((c) => c + (rand() - 0.5) * 10);
          if (spec.brick && y % 7 < 2) color = color.map((c) => c + 16);
        }
        const index = (y * width + x) * 4;
        for (let c = 0; c < 3; c++) data[index + c] = THREE.MathUtils.clamp(color[c], 0, 255);
        data[index + 3] = 255;
      }
      const texture = new THREE.DataTexture(data, width, height);
      texture.wrapS = texture.wrapT = THREE.RepeatWrapping;
      texture.magFilter = THREE.LinearFilter; texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true; texture.colorSpace = THREE.SRGBColorSpace; texture.needsUpdate = true;
      texture.repeat.set(1 / (3 * bays), 1 / (3.2 * rows));
      const mat = spec.glass
        ? new THREE.MeshStandardMaterial({ map: texture, roughness: 0.34, metalness: 0.45, vertexColors: true, side: THREE.DoubleSide, envMapIntensity: 0.85 })
        : new THREE.MeshStandardMaterial({ map: texture, roughness: 0.82, vertexColors: true, side: THREE.DoubleSide, envMapIntensity: 0.55 });
      facadeMaterialCache.set(key, mat);
      facadeVariants.push(mat);
      return mat;
    };
    const roofVertexTone = [0.4, 0.41, 0.4];
    // Prefer the rich ModernCity graph when available. `cities` remains the
    // compatibility projection sent by older Rust builds, so selecting one
    // source avoids drawing every building and road twice.
    // On a phone the per-city merged layers (up to 8000 buildings, every street) are
    // left out: the metre-scale city streams in as tiles when the camera is near it,
    // and a city's far form is built for the one city in view (see cityMasses).
    const renderCities = isConstrainedDevice
      ? []
      : result.modernCities?.length
      ? result.modernCities.map((city) => ({
          style: "modernChinese" as const,
          streets: [],
          blocks: city.blocks,
          buildings: city.buildings.map((building) => ({
            id: building.id,
            parcelId: building.parcelId,
            footprint: building.footprint,
            courtyard: null,
            height_metres: building.heightMetres,
            floors: building.floors,
            variant: building.variant,
            style: building.style,
            pitched: building.pitched,
            tierRing: building.tierRing,
            podiumFloors: building.podiumFloors,
            facade: building.facade,
            podiumHeightMetres: building.podiumHeightMetres,
            windowBays: building.windowBays,
            balconyBays: building.balconyBays,
            entranceCount: building.entranceCount,
            roof: building.roof,
          })),
          parcels: city.parcels.map((parcel) => ({
            boundary: parcel.ring,
            landUse: parcel.useType,
          })),
          sdRoads: [],
          hdRoads: city.hdRoads.map((road) => ({
            id: road.id,
            class: road.class,
            widthMetres: road.widthMetres,
            pathKm: road.centreline.map((point) => [point.x_km, point.y_km] as [number, number]),
            lanesForward: road.lanesForward,
            lanesBackward: road.lanesBackward,
            medianMetres: road.medianMetres,
            layer: road.layer,
            structure: road.structure,
            lanes: road.lanes,
            connectors: road.connectors,
          })),
          lanes: city.lanes ?? city.hdRoads.flatMap((road) => road.lanes ?? []),
          connectors: city.connectors ?? city.hdRoads.flatMap((road) => road.connectors ?? []),
          junctions: city.junctions ?? [],
          river: city.river ? { centerline: city.river, widthMetres: city.riverWidthMetres ?? 64 } : undefined,
          compounds: city.compounds ?? [],
          trees: city.trees ?? [],
        }))
      : result.cities ?? [];
    // A single merged facade layer supplies window rhythm at neighbourhood
    // scale. It is intentionally capped: the satellite image remains the
    // source of fine texture at regional scale, while a close orbit gets real
    // openings and reflections instead of unbroken colour boxes.
    const windowPositions: number[] = [];
    const windowNormals: number[] = [];
    const windowIndices: number[] = [];
    let windowCount = 0;
    const maxWindowCount = 220_000;
    const addFacadeWindows = (footprint: Array<{ x: number; z: number }>, baseY: number, heightMetres: number) => {
      if (windowCount >= maxWindowCount || footprint.length < 3) return;
      let area = 0;
      for (let index = 0; index < footprint.length; index += 1) {
        const next = footprint[(index + 1) % footprint.length];
        area += footprint[index].x * next.z - next.x * footprint[index].z;
      }
      const ccw = area > 0;
      const floorCount = THREE.MathUtils.clamp(Math.floor(heightMetres / 3.25) - 1, 1, 28);
      for (let index = 0; index < footprint.length && windowCount < maxWindowCount; index += 1) {
        const a = footprint[index];
        const b = footprint[(index + 1) % footprint.length];
        const dx = b.x - a.x;
        const dz = b.z - a.z;
        const lengthScene = Math.hypot(dx, dz);
        const lengthMetres = lengthScene * sceneToMetres;
        if (lengthMetres < 7) continue;
        const ux = dx / Math.max(1.0e-9, lengthScene);
        const uz = dz / Math.max(1.0e-9, lengthScene);
        // Right-hand normal for CCW rings, left-hand for CW rings.
        const nx = ccw ? uz : -uz;
        const nz = ccw ? -ux : ux;
        const bays = THREE.MathUtils.clamp(Math.floor(lengthMetres / 5.4), 1, 30);
        const bayStep = lengthScene / bays;
        const halfWidth = Math.min(0.78, bayStep * 0.31);
        for (let floor = 0; floor < floorCount && windowCount < maxWindowCount; floor += 1) {
          const sill = (floor + 1) * 3.25 + 0.38;
          if (sill + 1.45 > heightMetres) break;
          const y0 = baseY + sill * metresToScene;
          const y1 = y0 + 1.38 * metresToScene;
          for (let bay = 0; bay < bays && windowCount < maxWindowCount; bay += 1) {
            const centreX = a.x + ux * bayStep * (bay + 0.5) + nx * 0.012 * metresToScene;
            const centreZ = a.z + uz * bayStep * (bay + 0.5) + nz * 0.012 * metresToScene;
            const half = halfWidth * metresToScene;
            const p0x = centreX - ux * half;
            const p0z = centreZ - uz * half;
            const p1x = centreX + ux * half;
            const p1z = centreZ + uz * half;
            const base = windowPositions.length / 3;
            // Double-sided material keeps both clockwise and counter-clockwise
            // building rings readable while normals still drive sun response.
            windowPositions.push(
              p0x, y0, p0z,
              p1x, y0, p1z,
              p1x, y1, p1z,
              p0x, y1, p0z,
            );
            for (let vertex = 0; vertex < 4; vertex += 1) windowNormals.push(nx, 0, nz);
            windowIndices.push(base, base + 1, base + 2, base, base + 2, base + 3);
            windowCount += 1;
          }
        }
      }
    };
    // LOD materials are made transparent once and their opacity is driven by
    // view span. This avoids the hard on/off pops that made satellite-to-city
    // transitions look like a texture swap. Depth writes are restored at full
    // opacity so close buildings retain normal occlusion.
    const fadeMaterial = (material: THREE.Material, opacity: number) => {
      const value = THREE.MathUtils.clamp(opacity, 0, 1);
      const candidate = material as THREE.Material & { opacity?: number; transparent?: boolean; depthWrite?: boolean };
      const wasTransparent = candidate.transparent === true;
      candidate.transparent = true;
      if (candidate.opacity !== undefined) candidate.opacity = value;
      if (candidate.depthWrite !== undefined) {
        const wantedDepthWrite = value > 0.985;
        if (candidate.depthWrite !== wantedDepthWrite) {
          candidate.depthWrite = wantedDepthWrite;
          material.needsUpdate = true;
        }
      }
      if (!wasTransparent) material.needsUpdate = true;
    };
    const smoothFadeIn = (spanMetres: number, fullyVisibleBelow: number, fullyHiddenAbove: number) =>
      1 - THREE.MathUtils.smoothstep(spanMetres, fullyVisibleBelow, fullyHiddenAbove);
    const smoothFadeOut = (spanMetres: number, fullyHiddenBelow: number, fullyVisibleAbove: number) =>
      THREE.MathUtils.smoothstep(spanMetres, fullyHiddenBelow, fullyVisibleAbove);
    let buildingCount = 0;
    const FACADE_SETS: Record<string, number[]> = {
      curtain: [8, 9, 10, 11, 12, 13, 14, 15],
      residential: [0, 1, 3, 22, 23],
      stone: [18, 19, 16],
      other: [4, 5, 6, 7, 17, 20],
    };
    for (const city of renderCities) {
      for (const building of city.buildings ?? []) {
        if (buildingCount >= 8_000) break;
        if (building.footprint.length < 3) continue;
        const anchor = building.footprint[0];
        const sample = (salt: number) => {
          const v = Math.sin(anchor.x_km * 1271 + anchor.y_km * 3117 + config.seed * 0.013 + salt) * 43758.5453;
          return v - Math.floor(v);
        };
        const facadeName = String((building as UrbanBuilding & { facade?: string }).facade ?? "").toLowerCase();
        const set = facadeName.includes("curtain") ? FACADE_SETS.curtain
          : facadeName.includes("brick") ? FACADE_SETS.residential
          : facadeName.includes("stone") ? FACADE_SETS.stone
          : FACADE_SETS.other;
        const variant = set[Math.floor(sample(1) * set.length)];
        const style = facadeBucket(variant);
        const footprint = building.footprint.map((point) => ({
          x: (point.x_km - cityHalfExtentKm) * kilometreToScene,
          z: (point.y_km - cityHalfExtentKm) * kilometreToScene,
        }));
        const shape = new THREE.Shape();
        shape.moveTo(footprint[0].x, -footprint[0].z);
        for (const point of footprint.slice(1)) shape.lineTo(point.x, -point.z);
        shape.closePath();
        if (building.courtyard && building.courtyard.length >= 3) {
          const hole = new THREE.Path();
          const courtyard = building.courtyard.map((point) => ({
            x: (point.x_km - cityHalfExtentKm) * kilometreToScene,
            z: (point.y_km - cityHalfExtentKm) * kilometreToScene,
          }));
          hole.moveTo(courtyard[0].x, -courtyard[0].z);
          for (const point of courtyard.slice(1)) hole.lineTo(point.x, -point.z);
          hole.closePath();
          shape.holes.push(hole);
        }
        const centreX = footprint.reduce((sum, point) => sum + point.x, 0) / footprint.length;
        const centreZ = footprint.reduce((sum, point) => sum + point.z, 0) / footprint.length;
        const buildingGeometry = new THREE.ExtrudeGeometry(shape, {
          depth: building.height_metres * metresToScene,
          bevelEnabled: false,
          curveSegments: 1,
          steps: 1,
          UVGenerator: metreUVGenerator as unknown as THREE.ExtrudeGeometryOptions["UVGenerator"],
        });
        buildingGeometry.rotateX(-Math.PI / 2);
        buildingGeometry.translate(0, terrainHeightAt(centreX, centreZ) + 0.08 * metresToScene, 0);
        buildingGeometry.computeVertexNormals();
        // Extrusion vertices are triangle-local, so painting per-triangle is
        // safe: horizontal faces become flat roofs, walls stay white and let
        // the facade texture show at full strength.
        const buildingPositions = buildingGeometry.attributes.position as THREE.BufferAttribute;
        const buildingColours = new Float32Array(buildingPositions.count * 3).fill(1);
        const buildingUvs = buildingGeometry.attributes.uv.array as Float32Array;
        // 路口工坊移植:逐栋墙面色调(0.82-1.18 三通道微差),同一 tile
        // 的楼群从此读作各自不同的楼。
        const btint = 0.82 + sample(2) * 0.36;
        const warmth = (sample(3) - 0.5) * 0.15;
        const wallTint = [btint * (1 + warmth), btint, btint * (1 - warmth)];
        const bayOffset = 3 * Math.floor(sample(4) * bays);
        const floorOffset = 3.2 * Math.floor(sample(5) * rows);
        const floors = building.floors ?? 0;
        const floorScale = floors > 0 && building.height_metres > 0
          ? 3.2 * floors / building.height_metres : 1;
        const triA = new THREE.Vector3();
        const triB = new THREE.Vector3();
        const triC = new THREE.Vector3();
        for (let vertexIndex = 0; vertexIndex < buildingPositions.count; vertexIndex += 3) {
          triA.fromBufferAttribute(buildingPositions, vertexIndex);
          triB.fromBufferAttribute(buildingPositions, vertexIndex + 1);
          triC.fromBufferAttribute(buildingPositions, vertexIndex + 2);
          triB.sub(triA);
          triC.sub(triA);
          triA.crossVectors(triB, triC);
          if (Math.abs(triA.y) > 0.9 * triA.length()) {
            for (let corner = 0; corner < 3; corner += 1) {
              buildingColours[(vertexIndex + corner) * 3] = roofVertexTone[0];
              buildingColours[(vertexIndex + corner) * 3 + 1] = roofVertexTone[1];
              buildingColours[(vertexIndex + corner) * 3 + 2] = roofVertexTone[2];
              // Pin cap UVs to a flat wall texel so no window ghosting
              // appears on roofs viewed from above.
              buildingUvs[(vertexIndex + corner) * 2] = 0.02;
              buildingUvs[(vertexIndex + corner) * 2 + 1] = 0.06;
            }
          } else {
            for (let corner = 0; corner < 3; corner += 1) {
              const uv = (vertexIndex + corner) * 2;
              buildingUvs[uv] += bayOffset;
              buildingUvs[uv + 1] = buildingUvs[uv + 1] * floorScale + floorOffset;
              buildingColours[(vertexIndex + corner) * 3] = wallTint[0];
              buildingColours[(vertexIndex + corner) * 3 + 1] = wallTint[1];
              buildingColours[(vertexIndex + corner) * 3 + 2] = wallTint[2];
            }
          }
        }
        buildingGeometry.setAttribute("color", new THREE.BufferAttribute(buildingColours, 3));
        buildingGeometry.attributes.uv.needsUpdate = true;
        buildingGeometries.push(buildingGeometry);
        geometriesByStyle.get(style)!.push(buildingGeometry);
        // Baked facade textures already carry the punched-window pattern; the
        // separate dark window quads would only paint every wall black twice.
        if (!useBakedFacades) {
          addFacadeWindows(footprint, terrainHeightAt(centreX, centreZ) + 0.10 * metresToScene, building.height_metres);
        }
        buildingCount += 1;
      }
    }
    for (const [style, parts] of geometriesByStyle) {
      if (parts.length === 0) continue;
      const merged = mergeGeometries(parts, false);
      if (!merged) continue;
      merged.computeBoundingSphere();
      mergedBuildingGeometries.push(merged);
      const variant = Number(style.slice(1));
      const mesh = new THREE.Mesh(merged, facadeMaterial(variant));
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      cityGroup.add(mesh);
    }
    cityGroup.visible = false;
    scene.add(cityGroup);

    // --- the metre-scale city, mounted in this scene ------------------------
    // Mounting is incremental. `mountCity` only starts a resumable build; the
    // frame loop feeds it a few milliseconds a frame (`stepCityMount`), then warms
    // the GPU buffers a few megabytes a frame on a layer the main camera does not
    // see, and only when both are finished does the city appear. So the approach
    // to a city never shows a half-built one and never stalls on the build.
    const CITY_LOAD_DISTANCE_M = 6500;
    const CITY_UNLOAD_DISTANCE_M = 13000;
    const CITY_SLICE_MS = 4;
    // A frame already taking 60 ms+ is hitching regardless (software GL, a huge
    // window), and 4 ms slices would take minutes: scale the slice with it.
    const forcedSlice = Number(new URLSearchParams(window.location.search).get("cityslice"));
    const citySliceFor = (frameSeconds: number) => Number.isFinite(forcedSlice) && forcedSlice > 0
      ? forcedSlice
      : frameSeconds > 0.06 ? Math.min(250, frameSeconds * 200) : CITY_SLICE_MS;
    const CITY_WARM_LAYER = 7;
    const CITY_WARM_BYTES_PER_FRAME = 4 * 1024 * 1024;
    let cityLayer: CityLayer | null = null;
    let cityAnchor: THREE.Vector3 | null = null;
    let cityBuild: CityLayerBuild | null = null;
    let cityBuildData: CityScene | null = null;
    let cityWarm: { layer: CityLayer; pieces: THREE.Mesh[]; next: number; camera: THREE.PerspectiveCamera } | null = null;
    let cityWarmTarget: THREE.WebGLRenderTarget | null = null;
    const abandonCityMount = () => {
      cityBuild?.cancel();
      cityBuild = null;
      cityBuildData = null;
      if (cityWarm) {
        cityWarm.layer.dispose();
        cityWarm = null;
      }
    };
    const mountCity = (data: CityScene | null) => {
      abandonCityMount();
      if (cityLayer) {
        cityLayer.dispose();
        cityLayer = null;
        cityAnchor = null;
      }
      if (!data) return;
      offerFoliageMask(data.textures);
      cityBuild = beginCityLayer(data);
      cityBuildData = data;
      // Known up front so the unload test in `requestNearbyCity` works mid-build.
      cityAnchor = new THREE.Vector3(
        (data.origin[0] - cityHalfExtentKm) * kilometreToScene,
        0,
        (data.origin[1] - cityHalfExtentKm) * kilometreToScene,
      );
    };
    // Position the finished layer and start warming it.
    const beginCityWarm = (layer: CityLayer, data: CityScene) => {
      const worldX = (data.origin[0] - cityHalfExtentKm) * kilometreToScene;
      const worldZ = (data.origin[1] - cityHalfExtentKm) * kilometreToScene;
      layer.group.scale.setScalar(metresToScene);
      layer.group.rotation.y = -data.rotationRadians;
      // The terrain under the city was levelled 0.8 m below this, so the apron
      // and roadbed always sit on top of it.
      const groundY = terrainHeightAt(worldX, worldZ);
      layer.group.position.set(worldX, groundY + 0.12 * metresToScene, worldZ);
      // Static city: freeze every transform so three.js does not recompute them.
      layer.group.updateMatrixWorld(true);
      const pieces: THREE.Mesh[] = [];
      layer.group.traverse((object) => {
        if (object !== layer.group) object.matrixAutoUpdate = false;
        const piece = object as THREE.Mesh;
        if (piece.geometry && (piece.isMesh || (piece as unknown as { isInstancedMesh?: boolean }).isInstancedMesh)) {
          pieces.push(piece);
          piece.userData.wasVisible = piece.visible;
          piece.layers.set(CITY_WARM_LAYER);
          piece.visible = false;
        }
      });
      // Group by material so a batch introduces few new shader programs: linking
      // a program is the other big stall besides buffer upload.
      const materialOrder = new Map<string, number>();
      for (const piece of pieces) {
        const id = (piece.material as THREE.Material).uuid;
        if (!materialOrder.has(id)) materialOrder.set(id, materialOrder.size);
      }
      pieces.sort((a, b) => (materialOrder.get((a.material as THREE.Material).uuid) as number) - (materialOrder.get((b.material as THREE.Material).uuid) as number));
      const [minX, minZ, maxX, maxZ] = data.extentM;
      const radius = Math.max(maxX - minX, maxZ - minZ, 200) * 0.75 * metresToScene;
      const warmCamera = new THREE.PerspectiveCamera(120, 1, radius * 0.05, radius * 12);
      warmCamera.position.set(worldX, groundY + radius * 1.1, worldZ);
      warmCamera.up.set(0, 0, -1);
      warmCamera.lookAt(worldX, groundY, worldZ);
      warmCamera.layers.set(CITY_WARM_LAYER);
      warmCamera.updateMatrixWorld(true);
      scene.add(layer.group);
      cityWarm = { layer, pieces, next: 0, camera: warmCamera };
      cityWarmTarget ??= new THREE.WebGLRenderTarget(8, 8, { type: THREE.HalfFloatType });
    };
    const geometryBytes = (piece: THREE.Mesh) => {
      let bytes = 0;
      for (const name in piece.geometry.attributes) bytes += (piece.geometry.attributes[name] as THREE.BufferAttribute).array.byteLength;
      if (piece.geometry.index) bytes += piece.geometry.index.array.byteLength;
      return bytes;
    };
    // Called once per frame before rendering.
    const stepCityMount = (frameSeconds: number) => {
      const slowFrame = frameSeconds > 0.06 && !(forcedSlice > 0);
      if (cityBuild && cityBuildData) {
        if (cityBuild.step(citySliceFor(frameSeconds)) && cityBuild.layer) {
          const layer = cityBuild.layer;
          const data = cityBuildData;
          cityBuild = null;
          cityBuildData = null;
          beginCityWarm(layer, data);
        }
        return;
      }
      if (!cityWarm) return;
      const warm = cityWarm;
      const started = performance.now();
      const batch: THREE.Mesh[] = [];
      const batchMaterials = new Set<string>();
      let bytes = 0;
      const maxMaterials = slowFrame ? 24 : 3;
      while (warm.next < warm.pieces.length && bytes < CITY_WARM_BYTES_PER_FRAME * (slowFrame ? 8 : 1)) {
        const piece = warm.pieces[warm.next];
        const materialId = (piece.material as THREE.Material).uuid;
        if (batchMaterials.size >= maxMaterials && !batchMaterials.has(materialId)) break;
        batchMaterials.add(materialId);
        warm.next += 1;
        bytes += geometryBytes(piece);
        piece.visible = Boolean(piece.userData.wasVisible);
        batch.push(piece);
      }
      if (batch.length > 0) {
        // Draw this batch into a tiny target from above the city: everything is
        // in view, so buffers, textures and programs upload now, over several
        // frames, instead of in the frame the city appears.
        const target = cityWarmTarget as THREE.WebGLRenderTarget;
        // Hold back a pending shadow refresh: this pass sees only the city layer,
        // and must not consume (or draw) the shadow map meant for the real frame.
        const shadowPending = renderer.shadowMap.needsUpdate;
        renderer.shadowMap.needsUpdate = false;
        renderer.setRenderTarget(target);
        renderer.render(scene, warm.camera);
        renderer.setRenderTarget(null);
        renderer.shadowMap.needsUpdate = shadowPending;
        for (const piece of batch) piece.visible = false;
        perfTiming("cityWarmSliceMaxMs", performance.now() - started);
        perfTiming(`cityWarm${warm.next}Ms`, performance.now() - started);
      }
      if (warm.next >= warm.pieces.length) {
        for (const piece of warm.pieces) {
          piece.visible = Boolean(piece.userData.wasVisible);
          piece.layers.set(0);
        }
        cityLayer = warm.layer;
        cityWarm = null;
        console.info("[city] whole-city layer mounted");
        perfTiming("cityMountedAtS", performance.now() / 1000);
        renderer.shadowMap.needsUpdate = true;
      }
    };
    cityMountRef.current = mountCity;
    mountCity(cityLoadedRef.current);

    // --- the far and middle form of every city ------------------------------
    // Built from the plan that is already in the payload, so a city has its real
    // silhouette (same footprints, heights and street lines as the metre-scale
    // scene) at every zoom, with nothing to load. The detailed scene replaces it
    // in place once mounted, instead of a city appearing from a patch of texture.
    // Each mass is built from JS arrays (about 35 MB of heap per city, 700 MB for the
    // twenty of a payload), which is what killed phone tabs at the moment the scene
    // appeared. On a phone a city's mass is built only while the camera is within
    // `MASS_VIEW_DISTANCE_M` of it, one at a time, and dropped when it leaves; safe
    // mode builds none. Desktops build all of them up front, as before.
    const modernPlans = result.modernCities ?? [];
    const cityMasses: Array<CityMass | null> = modernPlans.map(() => null);
    const buildMass = (index: number) => {
      const plan = modernPlans[index];
      const mass = buildCityMass(plan, {
        toScene: (xKm, yKm) => [(xKm - cityHalfExtentKm) * kilometreToScene, (yKm - cityHalfExtentKm) * kilometreToScene],
        heightAt: terrainHeightAt,
        metresToScene,
      });
      scene.add(mass.mesh);
      if (mass.water) scene.add(mass.water);
      cityMasses[index] = mass;
    };
    const dropMass = (index: number) => {
      const mass = cityMasses[index];
      if (!mass) return;
      scene.remove(mass.mesh);
      if (mass.water) scene.remove(mass.water);
      mass.dispose();
      cityMasses[index] = null;
    };
    const MASS_VIEW_DISTANCE_M = 9000;
    let massFrame = 0;
    const streamCityMasses = () => {
      massFrame += 1;
      if (isSafeMode || massFrame % 30 !== 1) return;
      let nearest = -1;
      let nearestDistance = MASS_VIEW_DISTANCE_M;
      modernPlans.forEach((_plan, index) => {
        const site = citySites[index];
        if (!site) return;
        const dx = (site.xKm - cityHalfExtentKm) * kilometreToScene - camera.position.x;
        const dz = (site.yKm - cityHalfExtentKm) * kilometreToScene - camera.position.z;
        const distance = Math.hypot(dx, dz) * sceneToMetres;
        if (distance < nearestDistance) { nearestDistance = distance; nearest = index; }
      });
      cityMasses.forEach((mass, index) => { if (mass && index !== nearest) dropMass(index); });
      if (nearest >= 0 && !cityMasses[nearest]) buildMass(nearest);
    };
    if (!isConstrainedDevice) modernPlans.forEach((_plan, index) => buildMass(index));
    const updateCityMasses = () => {
      if (isConstrainedDevice) streamCityMasses();
      const detailed = cityLayer ? cityLoadedRef.current : null;
      cityMasses.forEach((mass, index) => {
        const site = citySites[index];
        if (!mass || !site) return;
        const replaced = detailed !== null
          && Math.hypot(detailed.origin[0] - site.xKm, detailed.origin[1] - site.yKm) < 0.05;
        if (mass.mesh.visible === replaced) mass.mesh.visible = !replaced;
        if (mass.water) mass.water.visible = !replaced;
      });
    };
    let cityCheckFrame = 0;
    // --- the metre-scale detail, streamed as tiles -------------------------------
    // Within reach of a city its detail is built tile by tile around the camera. Each
    // tile that is mounted hides its share of the far form, so the two never share a
    // surface. The whole-city request below is the older path, now switched off, so
    // the detail is never built twice.
    const TILE_STREAMING = true;
    const cityStreamers: Array<CityTileStreamer | null> = (result.modernCities ?? []).map(() => null);
    let tileFrame = 0;
    // `?tilelog` prints each city's tile states every half second, for checking the streamer.
    const tileLog = new URLSearchParams(window.location.search).has("tilelog");
    tileDebug.log = tileLog;
    // Milliseconds of tile building per frame. `?tilebudget=<ms>` raises it for the
    // software renderer in the audit, where a frame takes seconds anyway.
    const tileBudgetMs = Number(new URLSearchParams(window.location.search).get("tilebudget")) || (shotRef.current?.tileBudgetMs ?? cityQuality.tileBudgetMs);
    const streamCityTiles = (seconds: number) => {
      (result.modernCities ?? []).forEach((plan, index) => {
        const origin = plan.frame.origin;
        const worldX = (origin.x_km - cityHalfExtentKm) * kilometreToScene;
        const worldZ = (origin.y_km - cityHalfExtentKm) * kilometreToScene;
        const distanceM = Math.hypot(worldX - camera.position.x, worldZ - camera.position.z) * sceneToMetres;
        let streamer = cityStreamers[index];
        if (!streamer && distanceM < CITY_LOAD_DISTANCE_M) {
          // `?tileload=<m>` narrows the streamed range, for the software renderer in the audit.
          const tileLoadM = Number(new URLSearchParams(window.location.search).get("tileload")) || (shotRef.current?.tileLoadM ?? 0);
          streamer = new CityTileStreamer(index, loadCityTile, (column, row, mounted) => {
            cityMasses[index]?.setTileHidden(column, row, mounted);
          }, tileLoadM > 0 ? tileLoadM : undefined);
          // The same placement as the whole-city layer: the plan's origin, its
          // rotation, and its scale, on the ground that was levelled under it.
          const groundY = terrainHeightAt(worldX, worldZ);
          streamer.group.scale.setScalar(metresToScene);
          streamer.group.rotation.y = -plan.frame.rotationRadians;
          streamer.group.position.set(worldX, groundY + 0.12 * metresToScene, worldZ);
          streamer.group.updateMatrixWorld(true);
          scene.add(streamer.group);
          cityStreamers[index] = streamer;
        }
        if (!streamer) return;
        if (distanceM > CITY_UNLOAD_DISTANCE_M) {
          // Disposing restores each tile's far form through its callback.
          streamer.dispose();
          scene.remove(streamer.group);
          cityStreamers[index] = null;
          return;
        }
        // City-local metres: the group's transform undone, scale included, so the
        // inverse of the placement is already in metres.
        const local = streamer.group.worldToLocal(camera.position.clone());
        streamer.update(local, tileBudgetMs);
        streamer.tick(seconds, distanceM, camera);
        tileFrame += 1;
        if (tileLog && tileFrame % 30 === 0) console.log(`[tiles] city ${index} camera ${local.x.toFixed(0)},${local.z.toFixed(0)} ${JSON.stringify(streamer.summary())}`);
      });
    };

    const requestNearbyCity = () => {
      if (TILE_STREAMING) return;
      cityCheckFrame += 1;
      if (cityCheckFrame % 20 !== 0) return;
      let nearest = -1;
      let nearestDistance = Infinity;
      (result.modernCities ?? []).forEach((_city, index) => {
        const site = citySites[index];
        if (!site) return;
        const dx = (site.xKm - cityHalfExtentKm) * kilometreToScene - camera.position.x;
        const dz = (site.yKm - cityHalfExtentKm) * kilometreToScene - camera.position.z;
        const distance = Math.hypot(dx, dz, camera.position.y - terrainHeightAt(camera.position.x, camera.position.z)) * sceneToMetres;
        if (distance < nearestDistance) {
          nearestDistance = distance;
          nearest = index;
        }
      });
      const loaded = cityLoadedRef.current;
      // The mass layer already shows the whole city, so the detailed scene is a
      // replacement, not an arrival. Start loading while the swap is still
      // invisible (a few pixels of surface detail on an identical silhouette),
      // and unload with a wide margin so hovering at the boundary never thrashes.
      if (nearest >= 0 && nearestDistance < CITY_LOAD_DISTANCE_M) {
        if (!loaded || Math.hypot(loaded.origin[0] - citySites[nearest].xKm, loaded.origin[1] - citySites[nearest].yKm) > 0.05) {
          onNeedCityRef.current?.(nearest);
        }
      } else if (loaded && cityAnchor && nearestDistance > CITY_UNLOAD_DISTANCE_M) {
        onNeedCityRef.current?.(null);
      }
    };

    const facadeWindowGeometry = new THREE.BufferGeometry();
    if (windowPositions.length > 0) {
      facadeWindowGeometry.setAttribute("position", new THREE.Float32BufferAttribute(windowPositions, 3));
      facadeWindowGeometry.setAttribute("normal", new THREE.Float32BufferAttribute(windowNormals, 3));
      facadeWindowGeometry.setIndex(windowIndices);
      facadeWindowGeometry.computeBoundingSphere();
    }
    const facadeWindowMaterial = new THREE.MeshStandardMaterial({
      color: 0x263f49,
      roughness: 0.34,
      metalness: 0.34,
      emissive: 0x071116,
      emissiveIntensity: 0.08,
      side: THREE.DoubleSide,
      polygonOffset: true,
      polygonOffsetFactor: -1,
      polygonOffsetUnits: -1,
    });
    const facadeWindows = new THREE.Mesh(facadeWindowGeometry, facadeWindowMaterial);
    facadeWindows.visible = false;
    cityGroup.add(facadeWindows);

    // City streets are generated in the Rust model in kilometres.  Preserve
    // that physical scale here and build a small, merged ribbon per class so
    // the city reads as a connected district at macro and neighbourhood LODs.
    // ---- 路口工坊材质移植:像素函数 → 颜色+高度 → 切线空间法线贴图。
    // 所有地面共用世界空间 UV(uv = 米/4),256px 一格对应 4m,骨料约
    // 1.6cm/px,铺装缝 0.5m。高度分量烘焙成法线,骨料/凹缝/草簇在斜阳下
    // 有立体感,不再是"印在地上的图"。
    const citySurfaceMats = new Map<string, THREE.MeshStandardMaterial>();
    const surfaceTextures: THREE.DataTexture[] = [];
    const proceduralMaterial = (
      key: string,
      pixel: (x: number, y: number, rand: () => number) => number[],
      options: { size?: number; roughness?: number; metalness?: number; bump?: number; normalScale?: number } = {},
    ) => {
      const cached = citySurfaceMats.get(key);
      if (cached) return cached;
      let state = key.length * 131 + 7;
      const rand = () => {
        state = (state * 1664525 + 1013904223) >>> 0;
        return state / 4294967296;
      };
      const size = options.size ?? 256;
      const data = new Uint8Array(size * size * 4);
      const height = new Float32Array(size * size);
      let hasHeight = false;
      for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
        const c = pixel(x, y, rand);
        const i = (y * size + x) * 4;
        for (let k = 0; k < 3; k++) data[i + k] = THREE.MathUtils.clamp(c[k], 0, 255);
        data[i + 3] = 255;
        if (c.length > 3) { hasHeight = true; height[y * size + x] = c[3]; }
      }
      const texture = new THREE.DataTexture(data, size, size);
      texture.wrapS = texture.wrapT = THREE.RepeatWrapping;
      texture.magFilter = THREE.LinearFilter; texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true; texture.colorSpace = THREE.SRGBColorSpace; texture.anisotropy = 16;
      texture.needsUpdate = true;
      surfaceTextures.push(texture);
      const mat = new THREE.MeshStandardMaterial({ map: texture, roughness: options.roughness ?? 0.95, metalness: options.metalness ?? 0 });
      if (hasHeight) {
        const bump = options.bump ?? 2.2;
        const nd = new Uint8Array(size * size * 4);
        for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
          const l = height[y * size + (x + size - 1) % size], r = height[y * size + (x + 1) % size];
          const u = height[((y + size - 1) % size) * size + x], d = height[((y + 1) % size) * size + x];
          const nx = (l - r) * bump, ny = (u - d) * bump;
          const len = Math.hypot(nx, ny, 1) || 1, i = (y * size + x) * 4;
          nd[i] = (nx / len * 0.5 + 0.5) * 255; nd[i + 1] = (ny / len * 0.5 + 0.5) * 255;
          nd[i + 2] = (1 / len * 0.5 + 0.5) * 255; nd[i + 3] = 255;
        }
        const normalMap = new THREE.DataTexture(nd, size, size);
        normalMap.wrapS = normalMap.wrapT = THREE.RepeatWrapping;
        normalMap.magFilter = THREE.LinearFilter; normalMap.minFilter = THREE.LinearMipmapLinearFilter;
        normalMap.generateMipmaps = true; normalMap.needsUpdate = true;
        surfaceTextures.push(normalMap);
        mat.normalMap = normalMap;
        mat.normalScale = new THREE.Vector2(options.normalScale ?? 0.6, options.normalScale ?? 0.6);
      }
      citySurfaceMats.set(key, mat);
      return mat;
    };
    // 沥青:低频修补/泛白斑块 + 中频摊铺团块 + 高频骨料 + 亮石子。
    const cityAsphaltMaterial = () => proceduralMaterial('asphalt', (x, y, rand) => {
      const patch = Math.sin(x * 0.043 + Math.sin(y * 0.031) * 2.7) * Math.cos(y * 0.037 + x * 0.017) * 6;
      const clump = (rand() - 0.5) * 22;
      const grain = (rand() - 0.5) * 13;
      const stone = rand() < 0.045 ? 24 : 0;
      const v = 62 + patch + clump * 0.5 + grain + stone;
      return [v * 0.97, v, v * 1.05, 0.5 + (grain + stone) / 56 + (clump < -9 ? -0.14 : 0)];
    }, { roughness: 0.97, bump: 1.7, normalScale: 0.5 });
    // 人行道铺装:0.5×0.25m 错缝砖 + 凹缝 + 逐块色差与污渍。
    const cityPavingMaterial = () => proceduralMaterial('paving', (x, y, rand) => {
      const row = Math.floor(y / 16), off = (row % 2) * 16;
      const gx = (x + off) % 32, gy = y % 16;
      const joint = gx < 2 || gy < 2 ? -30 : 0;
      const bond = (Math.floor((x + off) / 32) + row) % 2 ? 5 : 0;
      const stain = Math.sin((x + row * 11) * 0.021) * Math.cos(y * 0.019) * 7;
      const n = (rand() - 0.5) * 7;
      const v = 152 + joint + bond + stain + n;
      return [v, v * 0.985, v * 0.94, 0.6 + (joint ? -0.42 : 0) + (rand() - 0.5) * 0.08];
    }, { roughness: 0.88, bump: 2.6, normalScale: 0.7 });
    // 草地:低频色斑 + 叶簇 + 枯黄斑,压低饱和度(真草坪从不是纯绿)。
    const cityGrassMaterial = () => proceduralMaterial('grass', (x, y, rand) => {
      const patch = Math.sin(x * 0.09 + y * 0.05) * Math.sin(y * 0.07 + 1.3) * 10;
      const dry = Math.sin(x * 0.017 + 1.1) * Math.cos(y * 0.013) > 0.74;
      const blade = rand() < 0.09 ? 20 : (rand() - 0.5) * 13;
      const col = [76 + patch + blade, 98 + patch + blade, 54 + patch * 0.7 + blade * 0.8];
      if (dry) { col[0] += 32; col[1] += 16; col[2] -= 6; }
      return [...col, 0.5 + blade / 60 + (rand() - 0.5) * 0.3];
    }, { roughness: 0.98, bump: 1.4, normalScale: 0.55 });

    const cityStreetGroup = new THREE.Group();
    const cityStreetGeometries: THREE.BufferGeometry[] = [];
    const citySidewalkGeometries: THREE.BufferGeometry[] = [];
    const citySurfaceTextures: THREE.DataTexture[] = [];
    const makeCitySurfaceTexture = (base: [number, number, number], seed: number) => {
      const size = 96;
      const data = new Uint8Array(size * size * 4);
      for (let y = 0; y < size; y += 1) for (let x = 0; x < size; x += 1) {
        const grain = ((x * 37 + y * 19 + seed * 23) % 31) - 15;
        const chip = (x * 13 + y * 7 + seed) % 97 === 0 ? 28 : 0;
        const index = (y * size + x) * 4;
        data[index] = THREE.MathUtils.clamp(base[0] + grain + chip, 0, 255);
        data[index + 1] = THREE.MathUtils.clamp(base[1] + grain + chip, 0, 255);
        data[index + 2] = THREE.MathUtils.clamp(base[2] + grain + chip, 0, 255);
        data[index + 3] = 255;
      }
      const texture = new THREE.DataTexture(data, size, size, THREE.RGBAFormat);
      texture.wrapS = THREE.RepeatWrapping;
      texture.wrapT = THREE.RepeatWrapping;
      texture.magFilter = THREE.LinearFilter;
      texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true;
      texture.colorSpace = THREE.SRGBColorSpace;
      texture.repeat.set(12, 12);
      texture.needsUpdate = true;
      citySurfaceTextures.push(texture);
      return texture;
    };
    // 路面全部走程序化沥青;人行道走错缝铺装(路口工坊配方)。
    const asphaltTexture = cityAsphaltMaterial().map;
    const avenueTexture = asphaltTexture;
    const streetTexture = asphaltTexture;
    const sidewalkTexture = cityPavingMaterial().map;
    const cityStreetMaterials = {
      boulevard: new THREE.MeshStandardMaterial({ map: asphaltTexture, color: 0x8c8f8d, roughness: 0.90, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }),
      avenue: new THREE.MeshStandardMaterial({ map: avenueTexture, color: 0x90918e, roughness: 0.93, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }),
      street: new THREE.MeshStandardMaterial({ map: streetTexture, color: 0x94948f, roughness: 0.95, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }),
      service: new THREE.MeshStandardMaterial({ map: streetTexture, color: 0x999a94, roughness: 0.98, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }),
    };
    const citySidewalkMaterial = new THREE.MeshStandardMaterial({ map: sidewalkTexture, color: 0xb5b4aa, roughness: 0.98, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 });
    const cityStreetParts: Record<keyof typeof cityStreetMaterials, THREE.BufferGeometry[]> = {
      boulevard: [],
      avenue: [],
      street: [],
      service: [],
    };

    const cityStreetRibbon = (from: UrbanPoint, to: UrbanPoint, widthMetres: number, liftMetres: number, elevationMetres = 0) => {
      const x0 = (from.x_km - cityHalfExtentKm) * kilometreToScene;
      const z0 = (from.y_km - cityHalfExtentKm) * kilometreToScene;
      const x1 = (to.x_km - cityHalfExtentKm) * kilometreToScene;
      const z1 = (to.y_km - cityHalfExtentKm) * kilometreToScene;
      const lengthMetres = Math.hypot(x1 - x0, z1 - z0) * sceneToMetres;
      const steps = Math.max(1, Math.ceil(lengthMetres / 90));
      const positions: number[] = [];
      const indices: number[] = [];
      for (let index = 0; index <= steps; index += 1) {
        const t = index / steps;
        const x = THREE.MathUtils.lerp(x0, x1, t);
        const z = THREE.MathUtils.lerp(z0, z1, t);
        const tangentX = x1 - x0;
        const tangentZ = z1 - z0;
        const tangentLength = Math.max(1.0e-9, Math.hypot(tangentX, tangentZ));
        const nx = -tangentZ / tangentLength;
        const nz = tangentX / tangentLength;
        const halfWidth = widthMetres * metresToScene * 0.5;
        const y = terrainHeightAt(x, z) + (liftMetres + elevationMetres) * metresToScene;
        positions.push(x + nx * halfWidth, y, z + nz * halfWidth, x - nx * halfWidth, y, z - nz * halfWidth);
      }
      for (let index = 0; index < steps; index += 1) {
        const vertex = index * 2;
        indices.push(vertex, vertex + 2, vertex + 1, vertex + 1, vertex + 2, vertex + 3);
      }
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      const uv: number[] = [];
      for (let index = 0; index < positions.length; index += 3) {
        uv.push(positions[index] * sceneToMetres / 4, positions[index + 2] * sceneToMetres / 4);
      }
      geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
      geometry.setIndex(indices);
      geometry.computeVertexNormals();
      return geometry;
    };

    const addCityStreet = (from: UrbanPoint, to: UrbanPoint, roadClass: string | undefined, width: number | undefined, elevationMetres = 0) => {
      if (!from || !to || !Number.isFinite(width) || (width ?? 0) <= 0) return;
      const normalizedClass = roadClass === "expressway" || roadClass === "arterial"
        ? "boulevard"
        : roadClass === "collector" ? "avenue"
        : roadClass === "local" ? "street"
        : roadClass;
      const style = (["boulevard", "avenue", "street", "service"] as string[]).includes(normalizedClass ?? "")
        ? normalizedClass as keyof typeof cityStreetParts
        : "street";
      // The pavement extends below the road to avoid a floating ribbon on
      // sloped terrain; the sidewalk is merged once per city for efficiency.
      const sidewalk = cityStreetRibbon(from, to, (width as number) + 5.0, 0.045, elevationMetres);
      const pavement = cityStreetRibbon(from, to, width as number, 0.075, elevationMetres);
      citySidewalkGeometries.push(sidewalk);
      cityStreetParts[style].push(pavement);
    };
    for (const city of renderCities) {
      for (const street of city.streets ?? []) {
            addCityStreet(street.from, street.to, street.class, street.widthMetres ?? street.width_metres);
      }
      // Modern Chinese payloads expose separate sparse (satellite) and high
      // detail road sets. Consume both so older `streets` payloads and the new
      // Rust model share one physical renderer.
      for (const road of [...(city.sdRoads ?? []), ...(city.hdRoads ?? [])]) {
        const width = ("widthMetres" in road ? road.widthMetres : undefined)
          ?? ("width_metres" in road ? road.width_metres : undefined);
        const path = ("pathKm" in road ? road.pathKm : undefined)
          ?? ("path_km" in road ? road.path_km : undefined);
        if (path && path.length >= 2) {
          for (let index = 0; index + 1 < path.length; index += 1) {
            addCityStreet(
              { x_km: path[index][0], y_km: path[index][1] },
              { x_km: path[index + 1][0], y_km: path[index + 1][1] },
              road.class,
              width,
              Number((road as UrbanRoad).layer ?? 0) > 0 ? 6.0 : 0,
            );
          }
        } else if ("from" in road && "to" in road && road.from && road.to) {
          addCityStreet(road.from, road.to, road.class, width);
        }
      }
    }
    const mergedSidewalks = citySidewalkGeometries.length > 0
      ? mergeGeometries(citySidewalkGeometries, false)
      : null;
    // mergeGeometries copies the attribute buffers. Dispose the per-street
    // staging meshes immediately; retaining hundreds of kilometre ribbons in
    // the heap made repeated terrain regeneration leak GPU memory.
    for (const geometry of citySidewalkGeometries) geometry.dispose();
    if (mergedSidewalks) {
      mergedSidewalks.computeBoundingSphere();
      cityStreetGroup.add(new THREE.Mesh(mergedSidewalks, citySidewalkMaterial));
      cityStreetGeometries.push(mergedSidewalks);
    }
    for (const style of Object.keys(cityStreetParts) as Array<keyof typeof cityStreetMaterials>) {
      const parts = cityStreetParts[style];
      if (parts.length === 0) continue;
      const merged = mergeGeometries(parts, false);
      for (const geometry of parts) geometry.dispose();
      if (!merged) continue;
      merged.computeBoundingSphere();
      cityStreetGroup.add(new THREE.Mesh(merged, cityStreetMaterials[style]));
      cityStreetGeometries.push(merged);
    }
    cityStreetGroup.visible = false;
    scene.add(cityStreetGroup);

    // The source city renderer carries markings as first-class geometry.  Do
    // the same here instead of trying to infer them from a single asphalt
    // ribbon: every lane keeps its physical offset, dashed divider and turn
    // arrow at close zoom.
    const cityDetailGroup = new THREE.Group();
    const cityDetailSourceGeometries: THREE.BufferGeometry[] = [];
    const cityDetailMergedGeometries: THREE.BufferGeometry[] = [];
    const cityDetailParts = new Map<THREE.Material, THREE.BufferGeometry[]>();
    // Every marking competes with the road ribbons in the depth buffer; the
    // road carries polygonOffset -2, so each marking pulls harder (-6) or it
    // silently loses the depth test and disappears under the asphalt.
    const markingOffset = { polygonOffset: true, polygonOffsetFactor: -6, polygonOffsetUnits: -6 };
    const cityDetailMaterials = {
      white: new THREE.MeshBasicMaterial({ color: 0xe9ebe4, transparent: true, opacity: 0.92, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      yellow: new THREE.MeshBasicMaterial({ color: 0xe6c35b, transparent: true, opacity: 0.96, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      median: new THREE.MeshStandardMaterial({ color: 0x7d827a, roughness: 0.9, transparent: true, opacity: 0.95, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      paving: new THREE.MeshStandardMaterial({ color: 0x8f8d80, roughness: 0.96, transparent: true, opacity: 0.85, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      arrow: new THREE.MeshBasicMaterial({ color: 0xdfe8df, transparent: true, opacity: 0.95, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      crosswalk: new THREE.MeshBasicMaterial({ color: 0xf2f0e4, transparent: true, opacity: 0.90, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      connectorLeft: new THREE.MeshBasicMaterial({ color: 0xcfd4cc, transparent: true, opacity: 0.30, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      connectorRight: new THREE.MeshBasicMaterial({ color: 0xcfd4cc, transparent: true, opacity: 0.30, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
      connectorThrough: new THREE.MeshBasicMaterial({ color: 0xcfd4cc, transparent: true, opacity: 0.30, side: THREE.DoubleSide, depthWrite: false, ...markingOffset }),
    };
    const addDetailGeometry = (geometry: THREE.BufferGeometry, material: THREE.Material) => {
      cityDetailSourceGeometries.push(geometry);
      const parts = cityDetailParts.get(material);
      if (parts) parts.push(geometry);
      else cityDetailParts.set(material, [geometry]);
    };
    const scenePath = (path: UrbanPoint[], offsetMetres = 0) => {
      const points = path.map((point) => ({
        ...point,
        x: (point.x_km - cityHalfExtentKm) * kilometreToScene,
        z: (point.y_km - cityHalfExtentKm) * kilometreToScene,
      }));
      return points.map((point, index) => {
        const previous = points[Math.max(0, index - 1)];
        const next = points[Math.min(points.length - 1, index + 1)];
        const tx = next.x - previous.x;
        const tz = next.z - previous.z;
        const length = Math.max(1.0e-9, Math.hypot(tx, tz));
        return {
          x: point.x - tz / length * offsetMetres * metresToScene,
          z: point.z + tx / length * offsetMetres * metresToScene,
        };
      });
    };
    const lineRibbon = (points: Array<{ x: number; z: number }>, widthMetres: number, liftMetres: number) => {
      if (points.length < 2) return null;
      const positions: number[] = [];
      const indices: number[] = [];
      for (let index = 0; index < points.length; index += 1) {
        const previous = points[Math.max(0, index - 1)];
        const next = points[Math.min(points.length - 1, index + 1)];
        const tx = next.x - previous.x;
        const tz = next.z - previous.z;
        const length = Math.max(1.0e-9, Math.hypot(tx, tz));
        const nx = -tz / length;
        const nz = tx / length;
        const half = widthMetres * metresToScene * 0.5;
        const y = terrainHeightAt(points[index].x, points[index].z) + liftMetres * metresToScene;
        positions.push(points[index].x + nx * half, y, points[index].z + nz * half,
          points[index].x - nx * half, y, points[index].z - nz * half);
      }
      for (let index = 0; index + 1 < points.length; index += 1) {
        const vertex = index * 2;
        indices.push(vertex, vertex + 2, vertex + 1, vertex + 1, vertex + 2, vertex + 3);
      }
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      geometry.setIndex(indices);
      geometry.computeVertexNormals();
      return geometry;
    };
    const addDetailRibbon = (path: UrbanPoint[], offsetMetres: number, widthMetres: number, liftMetres: number, material: THREE.Material) => {
      const geometry = lineRibbon(scenePath(path, offsetMetres), widthMetres, liftMetres);
      if (!geometry) return;
      addDetailGeometry(geometry, material);
    };
    const addDashedDetail = (path: UrbanPoint[], offsetMetres: number, widthMetres: number, dashMetres: number, gapMetres: number, material: THREE.Material, liftMetres = 0.10) => {
      const points = scenePath(path, offsetMetres);
      for (let index = 0; index + 1 < points.length; index += 1) {
        const a = points[index], b = points[index + 1];
        const lengthScene = Math.hypot(b.x - a.x, b.z - a.z);
        const lengthMetres = lengthScene * sceneToMetres;
        for (let cursor = 0; cursor < lengthMetres; cursor += dashMetres + gapMetres) {
          const end = Math.min(lengthMetres, cursor + dashMetres);
          if (end <= cursor + 0.05) continue;
          const t0 = cursor / Math.max(1.0e-9, lengthMetres);
          const t1 = end / Math.max(1.0e-9, lengthMetres);
          const geometry = lineRibbon([
            { x: THREE.MathUtils.lerp(a.x, b.x, t0), z: THREE.MathUtils.lerp(a.z, b.z, t0) },
            { x: THREE.MathUtils.lerp(a.x, b.x, t1), z: THREE.MathUtils.lerp(a.z, b.z, t1) },
          ], widthMetres, liftMetres);
          if (!geometry) continue;
          addDetailGeometry(geometry, material);
        }
      }
    };
    const addArrow = (path: UrbanPoint[], offsetMetres: number, material: THREE.Material, turn = "straight", liftMetres = 0.12) => {
      const points = scenePath(path, offsetMetres);
      if (points.length < 2) return;
      let total = 0;
      for (let index = 0; index + 1 < points.length; index += 1) total += Math.hypot(points[index + 1].x - points[index].x, points[index + 1].z - points[index].z);
      const target = Math.max(2 * metresToScene, total - 16 * metresToScene);
      let travelled = 0;
      let a = points[0], b = points[1];
      for (let index = 0; index + 1 < points.length; index += 1) {
        const segment = Math.hypot(points[index + 1].x - points[index].x, points[index + 1].z - points[index].z);
        if (travelled + segment >= target) { a = points[index]; b = points[index + 1]; break; }
        travelled += segment;
      }
      const tx = b.x - a.x, tz = b.z - a.z, length = Math.max(1.0e-9, Math.hypot(tx, tz));
      const ux = tx / length, uz = tz / length, nx = -uz, nz = ux;
      const centre = { x: a.x + ux * Math.min(8 * metresToScene, length * 0.45), z: a.z + uz * Math.min(8 * metresToScene, length * 0.45) };
      const arrowLength = 4.8 * metresToScene;
      const half = 1.35 * metresToScene;
      const tip = { x: centre.x + ux * arrowLength * 0.55, z: centre.z + uz * arrowLength * 0.55 };
      const tail = { x: centre.x - ux * arrowLength * 0.45, z: centre.z - uz * arrowLength * 0.45 };
      const wing = { x: centre.x - ux * arrowLength * 0.05, z: centre.z - uz * arrowLength * 0.05 };
      const turnOffset = turn === "left" ? -1 : turn === "right" ? 1 : 0;
      const vertices = [tip, { x: wing.x + nx * half, z: wing.z + nz * half }, tail,
        { x: wing.x - nx * half, z: wing.z - nz * half }];
      if (turnOffset !== 0) {
        const bend = turnOffset * 1.2 * metresToScene;
        vertices[0] = { x: vertices[0].x + nx * bend, z: vertices[0].z + nz * bend };
      }
      const y = terrainHeightAt(centre.x, centre.z) + liftMetres * metresToScene;
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(vertices.flatMap((point) => [point.x, y, point.z]), 3));
      geometry.setIndex([0, 1, 2, 0, 2, 3]);
      geometry.computeVertexNormals();
      addDetailGeometry(geometry, material);
    };

    for (const city of renderCities) {
      for (const road of city.hdRoads ?? []) {
        const roadRecord = road as UrbanRoad & { centreline?: UrbanPoint[]; lanes?: UrbanLane[] };
        const path = roadRecord.centreline
          ?? roadRecord.pathKm?.map(([x_km, y_km]) => ({ x_km, y_km }))
          ?? roadRecord.path_km?.map(([x_km, y_km]) => ({ x_km, y_km }))
          ?? [];
        if (path.length < 2) continue;
        const roadLift = Number(roadRecord.layer ?? 0) > 0 ? 6.0 : 0.0;
        const lanes = roadRecord.lanes ?? [];
        const laneCount = Math.max(1, lanes.length ? Math.max(...lanes.map((lane) => Number(lane.indexFromCurb ?? lane.index ?? 0) + 1)) : road.class === "expressway" ? 3 : road.class === "arterial" ? 3 : road.class === "collector" ? 2 : 1);
        const halfRoad = (road.widthMetres ?? 10) * 0.5;
        addDetailRibbon(path, -halfRoad + 0.35, 0.14, 0.11 + roadLift, cityDetailMaterials.white);
        addDetailRibbon(path, halfRoad - 0.35, 0.14, 0.11 + roadLift, cityDetailMaterials.white);
        const laneWidth = (road.widthMetres ?? 10) / Math.max(2, laneCount * 2);
        const dividerOffsets = lanes.length > 0
          ? [-1, 1].flatMap((direction) => {
              const centres = lanes
                .filter((lane) => Number(lane.direction ?? direction) === direction)
                .map((lane) => Math.abs(Number(lane.offsetMetres ?? 0)))
                .filter((offset) => Number.isFinite(offset))
                .sort((a, b) => a - b);
              return centres.slice(0, -1).map((offset, index) => direction * ((offset + centres[index + 1]) * 0.5));
            })
          : [-1, 1].flatMap((direction) => Array.from({ length: Math.max(0, laneCount - 1) }, (_, index) => direction * (index + 1) * laneWidth));
        for (const offset of dividerOffsets) {
          addDashedDetail(path, offset, 0.13, road.class === "expressway" ? 6 : 3, road.class === "expressway" ? 9 : 5, cityDetailMaterials.white, 0.10 + roadLift);
        }
        const medianMetres = Number((roadRecord as UrbanRoad & { medianMetres?: number }).medianMetres ?? 0);
        if (medianMetres > 0.3) {
          // Divided arterial/expressway: a physical median with barrier kerbs
          // instead of a painted centre line.
          addDetailRibbon(path, 0, medianMetres * 0.85, 0.115 + roadLift, cityDetailMaterials.median);
        } else if (road.class === "arterial" || road.class === "expressway") {
          addDetailRibbon(path, 0, 0.16, 0.12 + roadLift, cityDetailMaterials.yellow);
        }
        for (const lane of lanes) {
          const laneOffset = Number(lane.offsetMetres ?? 0);
          const markings = lane.markings ?? [];
          const arrow = markings.find((marking) => String(marking.kind).toLowerCase() === "arrow")?.arrow;
          const lanePath = Number(lane.direction ?? 1) < 0 ? path.slice().reverse() : path;
          if (arrow) addArrow(lanePath, laneOffset, cityDetailMaterials.arrow, String(arrow).toLowerCase().includes("left") ? "left" : String(arrow).toLowerCase().includes("right") ? "right" : "straight", 0.12 + roadLift);
        }
      }
      for (const lane of city.lanes ?? []) {
        const path = lane.path;
        if (path && path.length >= 2) {
          const lanePath = Number(lane.direction ?? 1) < 0 ? path.slice().reverse() : path;
          for (const marking of lane.markings ?? []) {
            if (String(marking.kind).toLowerCase() === "arrow") addArrow(lanePath, Number(lane.offsetMetres ?? 0), cityDetailMaterials.arrow, String(marking.arrow ?? "straight").toLowerCase().includes("left") ? "left" : String(marking.arrow ?? "").toLowerCase().includes("right") ? "right" : "straight");
          }
        }
      }
      for (const connector of [...(city.connectors ?? []), ...(city.junctions ?? []).flatMap((junction) => junction.connectors ?? [])]) {
        const path = connector.path ?? connector.centreline;
        if (!path || path.length < 2) continue;
        const movement = String(connector.movement ?? "through").toLowerCase();
        const material = movement.includes("left") ? cityDetailMaterials.connectorLeft : movement.includes("right") ? cityDetailMaterials.connectorRight : cityDetailMaterials.connectorThrough;
        addDetailRibbon(path, 0, connector.widthMetres ?? 0.22, 0.14, material);
        addArrow(path, 0, material, movement);
      }
      for (const junction of city.junctions ?? []) {
        for (const crosswalk of junction.crosswalks ?? []) {
          if (crosswalk.length < 2) continue;
          const a = crosswalk[0], b = crosswalk[crosswalk.length - 1];
          const dx = b.x_km - a.x_km, dz = b.y_km - a.y_km;
          const lengthKm = Math.hypot(dx, dz);
          if (lengthKm < 0.001) continue;
          const nx = -dz / lengthKm, nz = dx / lengthKm;
          for (let stripe = -3; stripe <= 3; stripe += 1) {
            const shift = stripe * 0.9 / 1000;
            const p0 = { x_km: a.x_km + nx * shift - dx / lengthKm * 2.0 / 1000, y_km: a.y_km + nz * shift - dz / lengthKm * 2.0 / 1000 };
            const p1 = { x_km: a.x_km + nx * shift + dx / lengthKm * 2.0 / 1000, y_km: a.y_km + nz * shift + dz / lengthKm * 2.0 / 1000 };
            addDetailRibbon([p0, p1], 0, 0.45, 0.15, cityDetailMaterials.crosswalk);
          }
        }
      }
    }
    for (const [material, parts] of cityDetailParts) {
      if (parts.length === 0) continue;
      const merged = parts.length === 1 ? parts[0] : mergeGeometries(parts, false);
      if (!merged) {
        for (const geometry of parts) geometry.dispose();
        continue;
      }
      if (merged !== parts[0]) for (const geometry of parts) geometry.dispose();
      merged.computeBoundingSphere();
      cityDetailMergedGeometries.push(merged);
      cityDetailGroup.add(new THREE.Mesh(merged, material));
    }
    cityDetailSourceGeometries.length = 0;
    cityDetailGroup.visible = false;
    scene.add(cityDetailGroup);

    // Compound walls, entrance portals and floor bands are the visual cues
    // that distinguish a Chinese neighbourhood from anonymous extruded
    // parcels.  Keep them in a separate close LOD so the regional terrain is
    // unaffected by thousands of small meshes.
    const cityArchitectureGroup = new THREE.Group();
    // Keep the rich close LOD, but submit one mesh per material instead of a
    // mesh for every wall, floor band and entrance.  The source city can
    // contain tens of thousands of these small parts.
    const cityArchitectureSourceGeometries: THREE.BufferGeometry[] = [];
    const cityArchitectureMergedGeometries: THREE.BufferGeometry[] = [];
    const cityArchitectureParts = new Map<THREE.Material, THREE.BufferGeometry[]>();
    const addArchitectureGeometry = (geometry: THREE.BufferGeometry, material: THREE.Material) => {
      cityArchitectureSourceGeometries.push(geometry);
      const parts = cityArchitectureParts.get(material);
      if (parts) parts.push(geometry);
      else cityArchitectureParts.set(material, [geometry]);
    };
    const cityFacadeMaterials: THREE.MeshStandardMaterial[] = [];
    const cityFacadeMaterialByColor = new Map<number, THREE.MeshStandardMaterial>();
    const citySignalGeometries: THREE.BufferGeometry[] = [];
    const citySignalMaterials: THREE.MeshStandardMaterial[] = [];
    const cityTreeGeometries: THREE.BufferGeometry[] = [];
    const cityTreeMaterials: THREE.MeshStandardMaterial[] = [];
    const compoundWallMaterial = new THREE.MeshStandardMaterial({ color: 0xcfc7b6, roughness: 0.86, transparent: true, opacity: 0.96 });
    const compoundCapMaterial = new THREE.MeshStandardMaterial({ color: 0x77736b, roughness: 0.74, transparent: true, opacity: 0.96 });
    const compoundGateMaterial = new THREE.MeshStandardMaterial({ color: 0x343b42, roughness: 0.46, metalness: 0.12, transparent: true, opacity: 0.98 });
    const balconyMaterial = new THREE.MeshStandardMaterial({ color: 0x646d70, roughness: 0.72, transparent: true, opacity: 0.78 });
    const podiumMaterial = new THREE.MeshStandardMaterial({ color: 0x8f9695, roughness: 0.82, transparent: true, opacity: 0.94 });
    const facadeDetailMaterial = new THREE.MeshStandardMaterial({ color: 0x667d85, roughness: 0.36, metalness: 0.08, transparent: true, opacity: 0.85 });
    const addCityBox = (x: number, y: number, z: number, width: number, height: number, depth: number, material: THREE.Material, angle = 0) => {
      const geometry = new THREE.BoxGeometry(width * metresToScene, height * metresToScene, depth * metresToScene);
      geometry.rotateY(-angle);
      geometry.translate(x, y, z);
      addArchitectureGeometry(geometry, material);
    };
    const addWallSegment = (a: UrbanPoint, b: UrbanPoint, heightMetres: number, material: THREE.Material) => {
      const A = scenePath([a])[0], B = scenePath([b])[0];
      if (!A || !B) return;
      const lengthMetres = Math.hypot(B.x - A.x, B.z - A.z) * sceneToMetres;
      if (lengthMetres < 1.2) return;
      const angle = Math.atan2(B.z - A.z, B.x - A.x);
      const x = (A.x + B.x) * 0.5, z = (A.z + B.z) * 0.5;
      const y = terrainHeightAt(x, z) + heightMetres * metresToScene * 0.5;
      addCityBox(x, y, z, lengthMetres, heightMetres, 0.28, material, angle);
      addCityBox(x, y + heightMetres * metresToScene * 0.53, z, lengthMetres + 0.1, 0.12, 0.44, compoundCapMaterial, angle);
    };
    const facadeColor = (facade: string | undefined) => {
      if (facade?.toLowerCase().includes("curtain")) return 0x6b858e;
      if (facade?.toLowerCase().includes("stone")) return 0xb1a58f;
      if (facade?.toLowerCase().includes("brick")) return 0xa98573;
      return 0x858c8d;
    };
    for (const city of renderCities) {
      for (const compound of city.compounds ?? []) {
        const boundary = compound.boundary ?? compound.wallRing;
        if (!boundary || boundary.length < 3) continue;
        for (let index = 0; index < boundary.length; index += 1) addWallSegment(boundary[index], boundary[(index + 1) % boundary.length], compound.fenceHeightMetres ?? 1.8, compoundWallMaterial);
        const gatePoints = compound.gatePoints ?? [];
        if (gatePoints.length >= 2) {
          const gateA = scenePath([gatePoints[0]])[0], gateB = scenePath([gatePoints[1]])[0];
          const gx = (gateA.x + gateB.x) * 0.5, gz = (gateA.z + gateB.z) * 0.5;
          const angle = Math.atan2(gateB.z - gateA.z, gateB.x - gateA.x);
          const nx = -Math.sin(angle), nz = Math.cos(angle);
          const base = terrainHeightAt(gx, gz);
          addCityBox(gx - nx * 5.5 * metresToScene, base + 2.1 * metresToScene, gz - nz * 5.5 * metresToScene, 0.9, 4.2, 0.9, compoundCapMaterial, angle);
          addCityBox(gx + nx * 5.5 * metresToScene, base + 2.1 * metresToScene, gz + nz * 5.5 * metresToScene, 0.9, 4.2, 0.9, compoundCapMaterial, angle);
          addCityBox(gx, base + 3.4 * metresToScene, gz, 12.4, 1.15, 0.45, compoundGateMaterial, angle);
          addCityBox(gx, base + 1.0 * metresToScene, gz, 0.22, 1.8, 0.18, compoundGateMaterial, angle);
        }
        for (const path of compound.paths ?? []) {
          const geometry = lineRibbon(scenePath(path), (compound.roadWidthMetres ?? 5) + 0.3, 0.12);
          if (!geometry) continue;
          addArchitectureGeometry(geometry, cityDetailMaterials.paving);
        }
      }
      for (const building of city.buildings ?? []) {
        if (building.footprint.length < 3) continue;
        const footprint = scenePath(building.footprint);
        const baseY = terrainHeightAt(footprint.reduce((sum, point) => sum + point.x, 0) / footprint.length, footprint.reduce((sum, point) => sum + point.z, 0) / footprint.length);
        const buildingRecord = building as UrbanBuilding & { heightMetres?: number };
        const buildingHeight = Number(buildingRecord.heightMetres ?? buildingRecord.height_metres ?? 3.2);
        const floors = Number(building.floors ?? Math.max(1, Math.round(buildingHeight / 3.2)));
        const podiumHeight = Number(building.podiumHeightMetres ?? 0);
        if (podiumHeight > 0) {
          const geometry = lineRibbon([...footprint, footprint[0]], 0.24, 0);
          if (geometry) {
            const positions = geometry.attributes.position as THREE.BufferAttribute;
            for (let index = 0; index < positions.count; index += 1) positions.setY(index, baseY + podiumHeight * metresToScene);
            positions.needsUpdate = true;
            addArchitectureGeometry(geometry, podiumMaterial);
          }
        }
        const facade = facadeColor(building.facade);
        let facadeMat = cityFacadeMaterialByColor.get(facade);
        if (!facadeMat) {
          facadeMat = new THREE.MeshStandardMaterial({ color: facade, roughness: 0.56, metalness: building.facade?.toLowerCase().includes("curtain") ? 0.18 : 0.02, transparent: true, opacity: 0.9 });
          cityFacadeMaterialByColor.set(facade, facadeMat);
          cityFacadeMaterials.push(facadeMat);
        }
        const bandEvery = building.balconyBays && building.balconyBays > 0 ? 2 : 4;
        for (let floor = 1; floor < floors; floor += bandEvery) {
          const geometry = lineRibbon([...footprint, footprint[0]], building.balconyBays && building.balconyBays > 0 ? 0.34 : 0.16, 0);
          if (!geometry) continue;
          const positions = geometry.attributes.position as THREE.BufferAttribute;
          const floorY = baseY + floor * 3.2 * metresToScene;
          for (let index = 0; index < positions.count; index += 1) positions.setY(index, floorY);
          positions.needsUpdate = true;
          addArchitectureGeometry(geometry, building.balconyBays && building.balconyBays > 0 ? balconyMaterial : facadeMat);
        }
        // Ground-floor entrance rhythm and curtain-wall mullions prevent the
        // close view from collapsing into a single coloured extrusion.
        const entranceCount = Math.max(1, Math.min(8, Number(building.entranceCount ?? 1)));
        for (let entrance = 0; entrance < entranceCount; entrance += 1) {
          const edge = footprint[entrance % footprint.length];
          const next = footprint[(entrance + 1) % footprint.length];
          const t = (entrance + 0.5) / entranceCount;
          const x = THREE.MathUtils.lerp(edge.x, next.x, t), z = THREE.MathUtils.lerp(edge.z, next.z, t);
          const dx = next.x - edge.x, dz = next.z - edge.z, length = Math.max(1.0e-9, Math.hypot(dx, dz));
          addCityBox(x, baseY + 1.15 * metresToScene, z, 1.4, 2.3, 0.08, facadeDetailMaterial, Math.atan2(dz, dx));
        }
      }
      for (const junction of city.junctions ?? []) {
        for (const head of junction.signalHeads ?? []) {
          const point = head.position;
          if (!point) continue;
          const x = (point.x_km - cityHalfExtentKm) * kilometreToScene;
          const z = (point.y_km - cityHalfExtentKm) * kilometreToScene;
          const base = terrainHeightAt(x, z);
          const height = Number(head.heightMetres ?? 5.8);
          addCityBox(x, base + height * metresToScene * 0.5, z, 0.12, height, 0.12, compoundGateMaterial);
          const aspect = String(head.aspects?.[0] ?? "red").toLowerCase();
          const signalMaterial = new THREE.MeshStandardMaterial({
            color: aspect.includes("green") ? 0x58d27d : aspect.includes("yellow") ? 0xe7c34f : 0xd74d4d,
            emissive: aspect.includes("green") ? 0x163d24 : aspect.includes("yellow") ? 0x493b12 : 0x461313,
            emissiveIntensity: 0.55,
            roughness: 0.30,
            transparent: true,
            opacity: 0.98,
          });
          citySignalMaterials.push(signalMaterial);
          const signalGeometry = new THREE.SphereGeometry(0.22 * metresToScene, 8, 6);
          signalGeometry.translate(x, base + (height - 0.45) * metresToScene, z);
          citySignalGeometries.push(signalGeometry);
          cityArchitectureGroup.add(new THREE.Mesh(signalGeometry, signalMaterial));
        }
      }
    }
    for (const [material, parts] of cityArchitectureParts) {
      if (parts.length === 0) continue;
      const merged = parts.length === 1 ? parts[0] : mergeGeometries(parts, false);
      if (!merged) {
        for (const geometry of parts) geometry.dispose();
        continue;
      }
      if (merged !== parts[0]) for (const geometry of parts) geometry.dispose();
      merged.computeBoundingSphere();
      cityArchitectureMergedGeometries.push(merged);
      cityArchitectureGroup.add(new THREE.Mesh(merged, material));
    }

    // ---- 路口工坊街景配件移植:灌木(低多边形球+flatShading)是绿篱/
    // 树冠/分隔带共用的植物体块原语。
    const barrierMaterial = new THREE.MeshStandardMaterial({ color: 0xb3b4a9, roughness: 0.85 });
    cityTreeMaterials.push(barrierMaterial);
    const BUSH_GREENS = [0x3f7038, 0x4c7f40, 0x37632f, 0x568a45];
    const bushMaterials = new Map<number, THREE.MeshStandardMaterial>();
    const bushMaterial = (color: number) => {
      let material = bushMaterials.get(color);
      if (!material) {
        material = new THREE.MeshStandardMaterial({ color, roughness: 0.95, flatShading: true });
        bushMaterials.set(color, material);
        cityTreeMaterials.push(material);
      }
      return material;
    };
    const bushPartsByMaterial = new Map<THREE.MeshStandardMaterial, THREE.BufferGeometry[]>();
    const addBush = (x: number, y: number, z: number, r: number, squish: number, seedValue: number) => {
      let state = seedValue >>> 0;
      const rand = () => { state = (state * 1664525 + 1013904223) >>> 0; return state / 4294967296; };
      const geometry = new THREE.SphereGeometry(r, 7, 5);
      geometry.scale(1, squish, 1);
      geometry.translate(x, y + r * squish * 0.62, z);
      const material = bushMaterial(BUSH_GREENS[Math.floor(rand() * BUSH_GREENS.length)]);
      const parts = bushPartsByMaterial.get(material);
      if (parts) parts.push(geometry);
      else bushPartsByMaterial.set(material, [geometry]);
    };

    // 观赏草丛:两片交叉的 alpha 裁剪面片,顶点色控制浓淡 —— 街景里最提
    // 气的一层细节。
    const tuftMaterialDef = (() => {
      const size = 64;
      const data = new Uint8Array(size * size * 4);
      let state = 9137;
      const rand = () => { state = (state * 1664525 + 1013904223) >>> 0; return state / 4294967296; };
      const blades = Array.from({ length: 10 }, () => ({
        x: 6 + rand() * (size - 12), w: 2.1 + rand() * 2.5, lean: (rand() - 0.5) * 20, tint: rand(),
      }));
      for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
        const v = 1 - y / size;
        let tint = -1;
        for (const b of blades) {
          const cx = b.x + b.lean * (1 - v);
          if (Math.abs(x - cx) < b.w * (0.3 + v * 0.7)) { tint = b.tint; break; }
        }
        const i = (y * size + x) * 4;
        data[i] = 58 + tint * 34;
        data[i + 1] = tint < 0 ? 0 : 124 + tint * 58 - v * 22;
        data[i + 2] = 48 + tint * 26;
        data[i + 3] = tint < 0 ? 0 : 255;
      }
      const texture = new THREE.DataTexture(data, size, size);
      texture.magFilter = THREE.LinearFilter; texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true; texture.colorSpace = THREE.SRGBColorSpace; texture.needsUpdate = true;
      return new THREE.MeshStandardMaterial({ map: texture, alphaTest: 0.5, side: THREE.DoubleSide, roughness: 0.95, vertexColors: true });
    })();
    cityTreeMaterials.push(tuftMaterialDef);
    {
      const tuftPos: number[] = [], tuftUv: number[] = [], tuftColors: number[] = [], tuftIndices: number[] = [];
      let tuftV = 0;
      let tuftBudget = 4200;
      let tuftState = 5151;
      const tuftRand = () => { tuftState = (tuftState * 1664525 + 1013904223) >>> 0; return tuftState / 4294967296; };
      const addTuft = (x: number, z: number, y: number, s: number) => {
        if (tuftBudget-- <= 0) return;
        const shade = 0.75 + tuftRand() * 0.45;
        for (let k = 0; k < 2; k++) {
          const a = tuftRand() * Math.PI + k * Math.PI / 2;
          const hx = Math.cos(a) * s / 2, hz = Math.sin(a) * s / 2;
          tuftPos.push(x - hx, y, z - hz, x + hx, y, z + hz, x + hx, y + s * 0.95, z + hz, x - hx, y + s * 0.95, z - hz);
          tuftUv.push(0, 0, 1, 0, 1, 1, 0, 1);
          for (let c = 0; c < 4; c++) tuftColors.push(shade, shade * (0.95 + tuftRand() * 0.12), shade * 0.88);
          tuftIndices.push(tuftV, tuftV + 1, tuftV + 2, tuftV, tuftV + 2, tuftV + 3);
          tuftV += 4;
        }
      };
      for (const city of result.modernCities ?? []) {
        for (const parcel of city.parcels ?? []) {
          const use = String((parcel as { useType?: string }).useType ?? "").toLowerCase();
          if (!use.includes("park")) continue;
          if (!parcel.ring || parcel.ring.length < 3) continue;
          let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
          for (const p of parcel.ring) {
            minX = Math.min(minX, p.x_km); maxX = Math.max(maxX, p.x_km);
            minY = Math.min(minY, p.y_km); maxY = Math.max(maxY, p.y_km);
          }
          const n = Math.min(24, Math.max(3, Math.round((maxX - minX) * (maxY - minY) * 1e6 * 0.03)));
          for (let k = 0; k < n * 3 && k < 90; k++) {
            const xKm = minX + tuftRand() * (maxX - minX);
            const zKm = minY + tuftRand() * (maxY - minY);
            const x = (xKm - cityHalfExtentKm) * kilometreToScene;
            const z = (zKm - cityHalfExtentKm) * kilometreToScene;
            addTuft(x, z, terrainHeightAt(x, z) + 0.06 * metresToScene, 0.55 * metresToScene * (0.75 + tuftRand() * 0.5) * 12.5);
          }
        }
        // 主干路中央绿化带:草地条 + 灌木列 + 草丛;快速路用混凝土护栏。
        for (const road of city.hdRoads ?? []) {
          const median = Number((road as { medianMetres?: number }).medianMetres ?? 0);
          if (median < 1.5 || road.bridge || Number(road.layer ?? 0) !== 0) continue;
          const path = road.centreline;
          if (!path || path.length < 2) continue;
          const scenePts = path.map((p) => ({
            x: (p.x_km - cityHalfExtentKm) * kilometreToScene,
            z: (p.y_km - cityHalfExtentKm) * kilometreToScene,
          }));
          const isExpressway = road.class === "expressway";
          for (let i = 0; i + 1 < scenePts.length; i++) {
            const a = scenePts[i], b = scenePts[i + 1];
            const segLen = Math.hypot(b.x - a.x, b.z - a.z) * sceneToMetres;
            const steps = Math.max(1, Math.round(segLen / 2.2));
            for (let step = 0; step < steps; step++) {
              const t = (step + 0.5) / steps;
              const x = a.x + (b.x - a.x) * t;
              const z = a.z + (b.z - a.z) * t;
              const y = terrainHeightAt(x, z) + 0.10 * metresToScene;
              const lateral = (tuftRand() - 0.5) * Math.max(0.3, median * 0.42) * metresToScene;
              const nx = -((b.z - a.z) / Math.max(1e-6, Math.hypot(b.x - a.x, b.z - a.z)));
              const nz = (b.x - a.x) / Math.max(1e-6, Math.hypot(b.x - a.x, b.z - a.z));
              if (isExpressway) {
                // 混凝土防撞护栏:0.8m 高的连续条带(分段箱体)。
                const geometry = new THREE.BoxGeometry(segLen / steps * metresToScene * 1.05, 0.8 * metresToScene, 0.35 * metresToScene);
                geometry.rotateY(-Math.atan2(b.z - a.z, b.x - a.x));
                geometry.translate(x, y + 0.4 * metresToScene, z);
                const parts = bushPartsByMaterial.get(barrierMaterial);
                if (parts) parts.push(geometry);
                else bushPartsByMaterial.set(barrierMaterial, [geometry]);
                continue;
              }
              addBush(
                x + nx * lateral, y, z + nz * lateral,
                (0.42 + tuftRand() * 0.4) * metresToScene * 12.5 * 0.09 + 0.42 * metresToScene,
                0.7 + tuftRand() * 0.3,
                (i * 31 + step * 7 + (road.id ?? 0) * 977) >>> 0,
              );
              if (tuftRand() < 0.35) addTuft(x, z, y, (0.4 + tuftRand() * 0.25) * metresToScene * 12.5 * 0.09 + 0.3 * metresToScene);
            }
          }
        }
        // 路灯:主干路/次干路两侧交错,~35m 一杆。杆 + 弯臂 + 灯头。
        const poleParts: THREE.BufferGeometry[] = [];
        const headParts: THREE.BufferGeometry[] = [];
        for (const road of city.hdRoads ?? []) {
          if (Number(road.layer ?? 0) !== 0) continue;
          if (road.class !== "arterial" && road.class !== "collector") continue;
          const path = road.centreline;
          if (!path || path.length < 2) continue;
          const scenePts = path.map((p) => ({
            x: (p.x_km - cityHalfExtentKm) * kilometreToScene,
            z: (p.y_km - cityHalfExtentKm) * kilometreToScene,
          }));
          let acc = 0;
          for (let i = 0; i + 1 < scenePts.length; i++) {
            const a = scenePts[i], b = scenePts[i + 1];
            const segLen = Math.hypot(b.x - a.x, b.z - a.z);
            const dirX = (b.x - a.x) / Math.max(1e-9, segLen);
            const dirZ = (b.z - a.z) / Math.max(1e-9, segLen);
            let cursor = acc;
            while (cursor < segLen) {
              const side = (Math.round((cursor + acc) / (35 * metresToScene)) % 2 === 0) ? 1 : -1;
              const x = a.x + dirX * cursor;
              const z = a.z + dirZ * cursor;
              const yaw = Math.atan2(-(dirZ), dirX);
              const nx = -dirZ * side, nz = dirX * side;
              const px = x + nx * (road.widthMetres * 0.5 + 4.5) * metresToScene;
              const pz = z + nz * (road.widthMetres * 0.5 + 4.5) * metresToScene;
              const py = terrainHeightAt(px, pz);
              const pole = new THREE.CylinderGeometry(0.06 * metresToScene, 0.1 * metresToScene, 7.6 * metresToScene, 6);
              pole.translate(px, py + 3.8 * metresToScene, pz);
              poleParts.push(pole);
              const armLen = 2.4 * metresToScene;
              const arm = new THREE.BoxGeometry(armLen, 0.09 * metresToScene, 0.09 * metresToScene);
              arm.translate(armLen / 2, 0, 0);
              arm.rotateY(yaw);
              arm.translate(px, py + 7.45 * metresToScene, pz);
              poleParts.push(arm);
              const head = new THREE.BoxGeometry(0.3 * metresToScene, 0.13 * metresToScene, 0.8 * metresToScene);
              head.translate(armLen - 0.25 * metresToScene, -0.14 * metresToScene, 0);
              head.rotateY(yaw);
              head.translate(px, py + 7.45 * metresToScene, pz);
              headParts.push(head);
              cursor += 35 * metresToScene;
            }
            acc += segLen;
          }
        }
        const lampPoleMaterial = new THREE.MeshStandardMaterial({ color: 0x4a5560, roughness: 0.6 });
        const lampHeadMaterial = new THREE.MeshStandardMaterial({ color: 0xd8e2e8, roughness: 0.4 });
        cityTreeMaterials.push(lampPoleMaterial, lampHeadMaterial);
        if (poleParts.length) {
          const merged = mergeGeometries(poleParts, false);
          for (const geometry of poleParts) geometry.dispose();
          if (merged) {
            merged.computeBoundingSphere();
            const mesh = new THREE.Mesh(merged, lampPoleMaterial);
            mesh.castShadow = true;
            cityArchitectureGroup.add(mesh);
          }
        }
        if (headParts.length) {
          const merged = mergeGeometries(headParts, false);
          for (const geometry of headParts) geometry.dispose();
          if (merged) {
            merged.computeBoundingSphere();
            cityArchitectureGroup.add(new THREE.Mesh(merged, lampHeadMaterial));
          }
        }
        // 人行道栏杆:主干路两侧,3m 一段,双横杆 + 立柱。
        const railingMaterial = new THREE.MeshStandardMaterial({ color: 0x9aa4a8, roughness: 0.5, metalness: 0.35 });
        cityTreeMaterials.push(railingMaterial);
        const railParts: THREE.BufferGeometry[] = [];
        for (const road of city.hdRoads ?? []) {
          if (Number(road.layer ?? 0) !== 0 || road.class !== "arterial" || road.bridge) continue;
          const path = road.centreline;
          if (!path || path.length < 2) continue;
          const scenePts = path.map((p) => ({
            x: (p.x_km - cityHalfExtentKm) * kilometreToScene,
            z: (p.y_km - cityHalfExtentKm) * kilometreToScene,
          }));
          for (const side of [-1, 1]) {
            for (let i = 0; i + 1 < scenePts.length; i++) {
              const a = scenePts[i], b = scenePts[i + 1];
              const segLen = Math.hypot(b.x - a.x, b.z - a.z) * sceneToMetres;
              const steps = Math.max(1, Math.round(segLen / 3));
              const nx = -((b.z - a.z) / Math.max(1e-9, Math.hypot(b.x - a.x, b.z - a.z)));
              const nz = (b.x - a.x) / Math.max(1e-9, Math.hypot(b.x - a.x, b.z - a.z));
              const offset = side * (road.widthMetres * 0.5 + 3.6) * metresToScene;
              for (let step = 0; step < steps; step++) {
                const t0 = step / steps, t1 = (step + 1) / steps;
                const x0 = a.x + (b.x - a.x) * t0 + nx * offset;
                const z0 = a.z + (b.z - a.z) * t0 + nz * offset;
                const x1 = a.x + (b.x - a.x) * t1 + nx * offset;
                const z1 = a.z + (b.z - a.z) * t1 + nz * offset;
                const y = terrainHeightAt((x0 + x1) / 2, (z0 + z1) / 2);
                const angle = Math.atan2(-(z1 - z0), x1 - x0);
                const len = Math.max(0.05, Math.hypot(x1 - x0, z1 - z0));
                for (const h of [0.52, 1.02]) {
                  const geometry = new THREE.BoxGeometry(len, 0.05 * metresToScene, 0.045 * metresToScene);
                  geometry.rotateY(-angle);
                  geometry.translate((x0 + x1) / 2, y + h * metresToScene, (z0 + z1) / 2);
                  railParts.push(geometry);
                }
                const post = new THREE.CylinderGeometry(0.022 * metresToScene, 0.022 * metresToScene, 1.06 * metresToScene, 5);
                post.translate(x1, y + 0.53 * metresToScene, z1);
                railParts.push(post);
              }
            }
          }
        }
        if (railParts.length) {
          const merged = mergeGeometries(railParts, false);
          for (const geometry of railParts) geometry.dispose();
          if (merged) {
            merged.computeBoundingSphere();
            const mesh = new THREE.Mesh(merged, railingMaterial);
            mesh.castShadow = true;
            cityArchitectureGroup.add(mesh);
          }
        }
      }
      for (const [material, parts] of bushPartsByMaterial) {
        if (parts.length === 0) continue;
        const merged = parts.length === 1 ? parts[0] : mergeGeometries(parts, false);
        if (!merged) continue;
        merged.computeBoundingSphere();
        const mesh = new THREE.Mesh(merged, material);
        cityArchitectureGroup.add(mesh);
      }
      {
        if (tuftV > 0) {
          const geo = new THREE.BufferGeometry();
          geo.setAttribute('position', new THREE.Float32BufferAttribute(tuftPos, 3));
          geo.setAttribute('uv', new THREE.Float32BufferAttribute(tuftUv, 2));
          geo.setAttribute('color', new THREE.Float32BufferAttribute(tuftColors, 3));
          geo.setIndex(tuftIndices);
          geo.computeVertexNormals();
          cityArchitectureGroup.add(new THREE.Mesh(geo, tuftMaterialDef));
        }
      }
    }

    cityArchitectureSourceGeometries.length = 0;
    cityArchitectureGroup.visible = false;
    scene.add(cityArchitectureGroup);

    // ---- 路口工坊树移植:锥形主干 + 手工五棱管枝干,枝梢围绕椭球壳分布
    // 22-32 张 alpha 裁剪叶簇卡(每张贴图约 26 片椭圆叶)。卡片法向向上
    // 偏置,背光叶片不会黑成剪影;顶点色 = 5 种叶色 × 高度阴影(廉价冠内
    // AO)。全城树按材质合并成两个 draw call。
    const LEAF_TONES = [0x5f8348, 0x6f9152, 0x4e7340, 0x7d9a55, 0x8a9d5e].map((c) => new THREE.Color(c));
    let leafCardTextureCache: THREE.DataTexture | null = null;
    const leafCardTexture = () => {
      if (leafCardTextureCache) return leafCardTextureCache;
      const S = 64;
      const data = new Uint8Array(S * S * 4);
      let state = 9931;
      const rand = () => { state = (state * 1664525 + 1013904223) >>> 0; return state / 4294967296; };
      for (let i = 0; i < 26; i++) {
        const cx = 6 + rand() * 52, cy = 6 + rand() * 52, ang = rand() * Math.PI;
        const len = 5.5 + rand() * 5.5, wid = 2.4 + rand() * 2.4;
        const ca = Math.cos(ang), sa = Math.sin(ang), shade = 0.72 + rand() * 0.36;
        for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) {
          const dx = x + 0.5 - cx, dy = y + 0.5 - cy;
          const u = dx * ca + dy * sa, v = -dx * sa + dy * ca;
          if (u * u / (len * len) + v * v / (wid * wid) > 1) continue;
          const idx = (y * S + x) * 4;
          const v255 = 226 * shade;
          data[idx] = v255; data[idx + 1] = v255; data[idx + 2] = v255; data[idx + 3] = 255;
        }
      }
      const texture = new THREE.DataTexture(data, S, S);
      texture.colorSpace = THREE.SRGBColorSpace;
      texture.magFilter = THREE.LinearFilter; texture.minFilter = THREE.LinearMipmapLinearFilter;
      texture.generateMipmaps = true; texture.needsUpdate = true;
      leafCardTextureCache = texture;
      return texture;
    };
    const leafCardMaterial = new THREE.MeshStandardMaterial({
      map: leafCardTexture(), color: 0xffffff, vertexColors: true, roughness: 0.88,
      side: THREE.DoubleSide, alphaTest: 0.45,
    });
    const barkMaterial = new THREE.MeshStandardMaterial({ color: 0x6b5945, roughness: 0.95 });
    cityTreeMaterials.push(leafCardMaterial, barkMaterial);

    const makeTreeGeometries = (xScene: number, yScene: number, zScene: number, size: number, seed: number) => {
      let state = seed >>> 0;
      const rand = () => { state = (state * 1664525 + 1013904223) >>> 0; return state / 4294967296; };
      const trunkH = size * (0.36 + rand() * 0.12);
      const woodPos: number[] = [], woodNorm: number[] = [], woodIdx: number[] = [];
      let wv = 0;
      const addBranch = (x0: number, y0: number, z0: number, bx: number, by: number, bz: number, r0: number, r1: number) => {
        const dx = bx - x0, dy = by - y0, dz = bz - z0;
        const len = Math.hypot(dx, dy, dz) || 0.01;
        const ux = dx / len, uy = dy / len, uz = dz / len;
        let px = -uy, py = ux, pz = 0;
        const pl = Math.hypot(px, py, pz);
        if (pl < 0.05) { px = 1; py = 0; pz = 0; } else { px /= pl; py /= pl; pz /= pl; }
        const qx = uy * pz - uz * py, qy = uz * px - ux * pz, qz = ux * py - uy * px;
        const sides = 5;
        for (let i = 0; i < sides; i++) {
          const a0 = i / sides * Math.PI * 2, a1 = (i + 1) / sides * Math.PI * 2;
          const ring = (t: number, r: number, a: number) => {
            const c = Math.cos(a) * r, s = Math.sin(a) * r;
            return [
              x0 + ux * len * t + px * c + qx * s, y0 + uy * len * t + py * c + qy * s, z0 + uz * len * t + pz * c + qz * s,
              Math.cos(a) * px + Math.sin(a) * qx, Math.cos(a) * py + Math.sin(a) * qy, Math.cos(a) * pz + Math.sin(a) * qz,
            ];
          };
          const v00 = ring(0, r0, a0), v01 = ring(0, r0, a1), v10 = ring(1, r1, a0), v11 = ring(1, r1, a1);
          woodPos.push(v00[0], v00[1], v00[2], v10[0], v10[1], v10[2], v11[0], v11[1], v11[2], v01[0], v01[1], v01[2]);
          woodNorm.push(v00[3], v00[4], v00[5], v10[3], v10[4], v10[5], v11[3], v11[4], v11[5], v01[3], v01[4], v01[5]);
          woodIdx.push(wv, wv + 1, wv + 2, wv, wv + 2, wv + 3);
          wv += 4;
        }
      };
      addBranch(0, 0, 0, 0, trunkH, 0, 0.07 + size * 0.032, 0.05 + size * 0.016);
      const branches = 8 + Math.floor(rand() * 4);
      const leafPos: number[] = [], leafColor: number[] = [], leafIdx: number[] = [], leafUv: number[] = [], leafNorm: number[] = [];
      let v = 0;
      const addCard = (cx: number, cy: number, cz: number, nx: number, ny: number, nz: number, s: number, tone: THREE.Color, shade: number) => {
        let ux = -nz, uy = 0, uz = nx;
        const ul = Math.hypot(ux, uy, uz);
        if (ul < 0.05) { ux = 1; uy = 0; uz = 0; } else { ux /= ul; uy /= ul; uz /= ul; }
        const bx = ny * uz - nz * uy, by = nz * ux - nx * uz, bz = nx * uy - ny * ux;
        const h = s * 0.5;
        // 法向向上偏置:叶面散射 + 透光,背光半冠不发黑。
        const nnx = nx * 0.4, nny = ny * 0.4 + 1.0, nnz = nz * 0.4;
        const nl = Math.hypot(nnx, nny, nnz) || 1;
        const corners: Array<[number, number]> = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
        for (const [su, sv] of corners) {
          leafPos.push(cx + (ux * su + bx * sv) * h, cy + (uy * su + by * sv) * h, cz + (uz * su + bz * sv) * h);
          leafNorm.push(nnx / nl, nny / nl, nnz / nl);
        }
        leafUv.push(0, 0, 1, 0, 1, 1, 0, 1);
        for (let k = 0; k < 4; k++) leafColor.push(tone.r * shade, tone.g * shade, tone.b * shade);
        leafIdx.push(v, v + 1, v + 2, v, v + 2, v + 3); v += 4;
      };
      for (let i = 0; i < branches; i++) {
        const angle = (i + rand() * 0.7) * (Math.PI * 2 / branches);
        const y = trunkH * (0.55 + (i / branches) * 0.6);
        const reach = size * (0.16 + rand() * 0.16);
        const bx = Math.cos(angle) * reach, bz = Math.sin(angle) * reach;
        const by = y + size * (0.18 + rand() * 0.24);
        addBranch(0, y, 0, bx, by, bz, 0.05, 0.02);
        const cr = size * (0.16 + rand() * 0.08);
        const cards = 22 + Math.floor(rand() * 10);
        const tone = LEAF_TONES[Math.floor(rand() * LEAF_TONES.length)];
        for (let c = 0; c < cards; c++) {
          const th = rand() * Math.PI * 2, ph = Math.acos(2 * rand() - 1);
          const rr = cr * (0.35 + rand() * 0.75);
          const px = bx + Math.sin(ph) * Math.cos(th) * rr;
          const py = by + Math.cos(ph) * rr * 0.85;
          const pz = bz + Math.sin(ph) * Math.sin(th) * rr;
          const nth = rand() * Math.PI * 2, nph = Math.acos(2 * rand() - 1);
          const nx = Math.sin(nph) * Math.cos(nth), ny = Math.cos(nph) * 0.6, nz = Math.sin(nph) * Math.sin(nth);
          const s = size * (0.15 + rand() * 0.13);
          const lift = Math.max(0, Math.min(1, (py - 0.4 * size) / (size * 0.9)));
          const shade = (0.74 + rand() * 0.36) * (0.78 + 0.3 * lift);
          addCard(px, py, pz, nx, ny, nz, s, tone, shade);
        }
      }
      const scale = metresToScene;
      const wood = new THREE.BufferGeometry();
      const woodScaled: number[] = [];
      for (const value of woodPos) woodScaled.push(value * scale);
      wood.setAttribute('position', new THREE.Float32BufferAttribute(woodScaled, 3));
      wood.setAttribute('normal', new THREE.Float32BufferAttribute(woodNorm, 3));
      wood.setAttribute('uv', new THREE.Float32BufferAttribute(new Array(wv * 2).fill(0), 2));
      wood.setIndex(woodIdx);
      wood.translate(xScene, yScene, zScene);
      const leaves = new THREE.BufferGeometry();
      const leafScaled: number[] = [];
      for (const value of leafPos) leafScaled.push(value * scale);
      leaves.setAttribute('position', new THREE.Float32BufferAttribute(leafScaled, 3));
      leaves.setAttribute('color', new THREE.Float32BufferAttribute(leafColor, 3));
      leaves.setAttribute('normal', new THREE.Float32BufferAttribute(leafNorm, 3));
      leaves.setAttribute('uv', new THREE.Float32BufferAttribute(leafUv, 2));
      leaves.setIndex(leafIdx);
      leaves.translate(xScene, yScene, zScene);
      return { wood, leaves };
    };

    const cityTrees = renderCities.flatMap((city) => city.trees ?? []);
    {
      // 密度上限:一座城最多 1200 棵(等距抽样),其余由卫星纹理承载。
      const cap = 1200;
      const stride = Math.max(1, Math.ceil(cityTrees.length / cap));
      const woodParts: THREE.BufferGeometry[] = [];
      const leafParts: THREE.BufferGeometry[] = [];
      let treeIndex = 0;
      for (let index = 0; index < cityTrees.length; index += stride) {
        const tree = cityTrees[index];
        const point = tree?.point ?? { x_km: tree?.x_km ?? 0, y_km: tree?.y_km ?? 0 };
        const x = (point.x_km - cityHalfExtentKm) * kilometreToScene;
        const z = (point.y_km - cityHalfExtentKm) * kilometreToScene;
        const y = terrainHeightAt(x, z);
        const size = THREE.MathUtils.clamp(Number(tree?.heightMetres ?? 10), 4, 26);
        const pair = makeTreeGeometries(x, y, z, size, ((tree?.id ?? treeIndex) * 7919 + 17) >>> 0);
        woodParts.push(pair.wood);
        leafParts.push(pair.leaves);
        treeIndex += 1;
      }
      const mergedWood = woodParts.length ? mergeGeometries(woodParts, false) : null;
      for (const geometry of woodParts) geometry.dispose();
      const mergedLeaves = leafParts.length ? mergeGeometries(leafParts, false) : null;
      for (const geometry of leafParts) geometry.dispose();
      if (mergedWood) {
        mergedWood.computeBoundingSphere();
        const mesh = new THREE.Mesh(mergedWood, barkMaterial);
        mesh.castShadow = true;
        cityArchitectureGroup.add(mesh);
        cityTreeGeometries.push(mergedWood);
      }
      if (mergedLeaves) {
        mergedLeaves.computeBoundingSphere();
        const mesh = new THREE.Mesh(mergedLeaves, leafCardMaterial);
        cityArchitectureGroup.add(mesh);
        cityTreeGeometries.push(mergedLeaves);
      }
    }

    // Parcel and river overlays are optional in the legacy payload.  When the
    // Rust city generator supplies them they provide a useful intermediate LOD
    // between the baked terrain texture and individual building masses.
    const cityParcelGroup = new THREE.Group();
    const cityParcelGeometries: THREE.BufferGeometry[] = [];
    const cityParcelMergedGeometries: THREE.BufferGeometry[] = [];
    const cityParcelMaterials = {
      residential: new THREE.MeshStandardMaterial({ color: 0x8f9690, roughness: 1.0, transparent: true, opacity: 0.34, depthWrite: false }),
      commercial: new THREE.MeshStandardMaterial({ color: 0xa69779, roughness: 0.98, transparent: true, opacity: 0.38, depthWrite: false }),
      green: new THREE.MeshStandardMaterial({ color: 0x5e815c, roughness: 1.0, transparent: true, opacity: 0.42, depthWrite: false }),
    };
    const cityParcelParts: Record<keyof typeof cityParcelMaterials, THREE.BufferGeometry[]> = {
      residential: [], commercial: [], green: [],
    };
    const cityRiverGroup = new THREE.Group();
    const cityRiverGeometries: THREE.BufferGeometry[] = [];
    const cityRiverSourceGeometries: THREE.BufferGeometry[] = [];
    const cityRiverMaterial = new THREE.MeshStandardMaterial({ color: 0x2d6e7a, roughness: 0.2, metalness: 0.08, transparent: true, opacity: 0.84, depthWrite: false });
    for (const city of renderCities) {
      for (const parcel of city.parcels ?? []) {
        if (!parcel.boundary || parcel.boundary.length < 3) continue;
        const footprint = parcel.boundary.map((point) => ({
          x: (point.x_km - cityHalfExtentKm) * kilometreToScene,
          z: (point.y_km - cityHalfExtentKm) * kilometreToScene,
        }));
        const shape = new THREE.Shape();
        shape.moveTo(footprint[0].x, -footprint[0].z);
        for (const point of footprint.slice(1)) shape.lineTo(point.x, -point.z);
        shape.closePath();
        const geometry = new THREE.ShapeGeometry(shape);
        geometry.rotateX(-Math.PI / 2);
        const centreX = footprint.reduce((sum, point) => sum + point.x, 0) / footprint.length;
        const centreZ = footprint.reduce((sum, point) => sum + point.z, 0) / footprint.length;
        geometry.translate(0, terrainHeightAt(centreX, centreZ) + 0.032 * metresToScene, 0);
        const use = (("landUse" in parcel ? parcel.landUse : "land_use" in parcel ? parcel.land_use : undefined) ?? "residential").toLowerCase();
        const style = use.includes("park") || use.includes("green") || use.includes("water")
          ? "green" : use.includes("commercial") || use.includes("office") || use.includes("mixed") ? "commercial" : "residential";
        cityParcelParts[style].push(geometry);
        cityParcelGeometries.push(geometry);
      }
      const river = city.river;
      if (river) {
        const tuplePath = ("centerline_km" in river ? river.centerline_km : undefined)
          ?? ("path_km" in river ? river.path_km : undefined);
        const pointPath = ("centerline" in river ? river.centerline : undefined)
          ?? ("path" in river ? river.path : undefined);
        const points: UrbanPoint[] = pointPath ?? tuplePath?.map(([x_km, y_km]) => ({ x_km, y_km })) ?? [];
        const width = ("widthMetres" in river ? river.widthMetres : undefined)
          ?? ("width_metres" in river ? river.width_metres : undefined)
          ?? 24;
        for (let index = 0; index + 1 < points.length; index += 1) {
          const geometry = cityStreetRibbon(points[index], points[index + 1], width, 0.055);
          cityRiverGeometries.push(geometry);
          cityRiverSourceGeometries.push(geometry);
        }
      }
    }
    for (const style of Object.keys(cityParcelParts) as Array<keyof typeof cityParcelMaterials>) {
      const parts = cityParcelParts[style];
      if (parts.length === 0) continue;
      const merged = mergeGeometries(parts, false);
      if (!merged) continue;
      merged.computeBoundingSphere();
      cityParcelGroup.add(new THREE.Mesh(merged, cityParcelMaterials[style]));
      cityParcelMergedGeometries.push(merged);
    }
    const mergedRiver = cityRiverGeometries.length > 0
      ? mergeGeometries(cityRiverGeometries, false)
      : null;
    if (mergedRiver) {
      mergedRiver.computeBoundingSphere();
      cityRiverGroup.add(new THREE.Mesh(mergedRiver, cityRiverMaterial));
      cityRiverGeometries.length = 0;
      cityRiverGeometries.push(mergedRiver);
    }
    // Sources are copied by mergeGeometries; release them before the first
    // frame. The merged buffers are retained for cleanup below.
    for (const source of cityParcelGeometries) source.dispose();
    for (const source of cityRiverSourceGeometries) source.dispose();
    cityParcelGroup.visible = false;
    cityRiverGroup.visible = false;
    scene.add(cityParcelGroup, cityRiverGroup);

    // City ground: a terrain-following paved surface under each settlement.
    // The baked satellite texture runs tens of metres per pixel, so at street
    // zoom the ground between roads is featureless mush — the city carries
    // its own high-frequency paver ground instead, with parcels and grass
    // tinted on top by the overlay above.
    // 城市基底改为程序化草地(真草坪不是纯绿),地块 tint 叠加其上。
    const cityGroundMaterial = cityGrassMaterial();
    for (const city of result.modernCities ?? []) {
      const cityNodes = city.nodes ?? [];
      if (cityNodes.length === 0) continue;
      let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
      for (const node of cityNodes) {
        minX = Math.min(minX, node.point.x_km); maxX = Math.max(maxX, node.point.x_km);
        minY = Math.min(minY, node.point.y_km); maxY = Math.max(maxY, node.point.y_km);
      }
      const marginKm = 0.12;
      minX -= marginKm; maxX += marginKm; minY -= marginKm; maxY += marginKm;
      const divisions = 18;
      const x0 = (minX - cityHalfExtentKm) * kilometreToScene;
      const x1 = (maxX - cityHalfExtentKm) * kilometreToScene;
      const z0 = (minY - cityHalfExtentKm) * kilometreToScene;
      const z1 = (maxY - cityHalfExtentKm) * kilometreToScene;
      const positions: number[] = [];
      const uvs: number[] = [];
      const indices: number[] = [];
      for (let iz = 0; iz <= divisions; iz += 1) {
        for (let ix = 0; ix <= divisions; ix += 1) {
          const x = x0 + (x1 - x0) * ix / divisions;
          const z = z0 + (z1 - z0) * iz / divisions;
          positions.push(x, terrainHeightAt(x, z) + 0.02 * metresToScene, z);
          uvs.push(x / metresToScene / 4, z / metresToScene / 4);
        }
      }
      for (let iz = 0; iz < divisions; iz += 1) {
        for (let ix = 0; ix < divisions; ix += 1) {
          const a = iz * (divisions + 1) + ix;
          indices.push(a, a + divisions + 1, a + 1, a + 1, a + divisions + 1, a + divisions + 2);
        }
      }
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
      geometry.setIndex(indices);
      geometry.computeVertexNormals();
      const groundMesh = new THREE.Mesh(geometry, cityGroundMaterial);
      groundMesh.renderOrder = -1;
      cityGroup.add(groundMesh);
    }

    // Roads remain vectors until this near-field LOD. Their physical widths
    // are converted with the same metres-to-scene factor as elevation, so a
    // 7.2 m collector is 7.2 m wide from both an overhead and street camera.
    type RoadSample = { x: number; y: number; z: number; nx: number; nz: number; distanceMetres: number };
    const roadSurfaceGroup = new THREE.Group();
    const roadMarkingGroup = new THREE.Group();
    const asphaltMaterial = new THREE.MeshStandardMaterial({
      color: 0x4d4e4c,
      roughness: 0.93,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      polygonOffsetUnits: -2,
    });
    const dirtRoadMaterial = new THREE.MeshStandardMaterial({
      color: 0x796447,
      roughness: 1.0,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      polygonOffsetUnits: -2,
    });
    const whiteMarkingMaterial = new THREE.MeshBasicMaterial({
      color: 0xe7e4d8,
      polygonOffset: true,
      polygonOffsetFactor: -4,
      polygonOffsetUnits: -4,
    });
    const yellowMarkingMaterial = new THREE.MeshBasicMaterial({
      color: 0xd8ad32,
      polygonOffset: true,
      polygonOffsetFactor: -4,
      polygonOffsetUnits: -4,
    });
    const roadGeometries: THREE.BufferGeometry[] = [];
    const roadHalfExtentKm = result.worldSizeKm * 0.5;

    const prepareRoadSamples = (pathKm: [number, number][]) => {
      if (pathKm.length < 2) return [] as RoadSample[];
      let refined = pathKm.map(([x, z]) => [x, z] as [number, number]);
      for (let pass = 0; pass < 2; pass += 1) {
        const next: [number, number][] = [refined[0]];
        for (let index = 0; index + 1 < refined.length; index += 1) {
          const a = refined[index];
          const b = refined[index + 1];
          next.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
          next.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
        }
        next.push(refined[refined.length - 1]);
        refined = next;
      }
      const points: Array<{ x: number; y: number; z: number; distanceMetres: number }> = [];
      let distanceMetres = 0;
      for (let index = 0; index + 1 < refined.length; index += 1) {
        const a = refined[index];
        const b = refined[index + 1];
        const lengthMetres = Math.hypot(b[0] - a[0], b[1] - a[1]) * 1000;
        const steps = Math.max(1, Math.ceil(lengthMetres / 80));
        for (let step = index === 0 ? 0 : 1; step <= steps; step += 1) {
          const t = step / steps;
          const kmX = THREE.MathUtils.lerp(a[0], b[0], t);
          const kmZ = THREE.MathUtils.lerp(a[1], b[1], t);
          const x = (kmX - roadHalfExtentKm) * 1000 * metresToScene;
          const z = (kmZ - roadHalfExtentKm) * 1000 * metresToScene;
          if (points.length > 0) {
            const previous = points[points.length - 1];
            distanceMetres += Math.hypot(x - previous.x, z - previous.z) * sceneToMetres;
          }
          points.push({ x, z, y: terrainHeightAt(x, z) + 0.06 * metresToScene, distanceMetres });
        }
      }
      return points.map((point, index) => {
        const previous = points[Math.max(0, index - 1)];
        const next = points[Math.min(points.length - 1, index + 1)];
        const length = Math.max(1.0e-9, Math.hypot(next.x - previous.x, next.z - previous.z));
        return { ...point, nx: -(next.z - previous.z) / length, nz: (next.x - previous.x) / length };
      });
    };

    const solidRibbon = (samples: RoadSample[], widthMetres: number, offsetMetres = 0) => {
      const positions: number[] = [];
      const indices: number[] = [];
      const halfWidth = widthMetres * metresToScene * 0.5;
      const offset = offsetMetres * metresToScene;
      for (const sample of samples) {
        const centreX = sample.x + sample.nx * offset;
        const centreZ = sample.z + sample.nz * offset;
        positions.push(
          centreX + sample.nx * halfWidth, sample.y, centreZ + sample.nz * halfWidth,
          centreX - sample.nx * halfWidth, sample.y, centreZ - sample.nz * halfWidth,
        );
      }
      for (let index = 0; index + 1 < samples.length; index += 1) {
        const vertex = index * 2;
        indices.push(vertex, vertex + 2, vertex + 1, vertex + 1, vertex + 2, vertex + 3);
      }
      const ribbon = new THREE.BufferGeometry();
      ribbon.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      ribbon.setIndex(indices);
      ribbon.computeVertexNormals();
      roadGeometries.push(ribbon);
      return ribbon;
    };

    const dashedRibbon = (samples: RoadSample[], widthMetres: number, offsetMetres: number) => {
      const positions: number[] = [];
      const indices: number[] = [];
      const halfWidth = widthMetres * metresToScene * 0.5;
      for (let index = 0; index + 1 < samples.length; index += 1) {
        const a = samples[index];
        const b = samples[index + 1];
        const segmentLength = b.distanceMetres - a.distanceMetres;
        let cursor = a.distanceMetres;
        while (cursor < b.distanceMetres) {
          const cycle = cursor % 9;
          const dashStart = cycle < 3 ? cursor : cursor + (9 - cycle);
          const dashEnd = Math.min(b.distanceMetres, dashStart + 3);
          if (dashStart >= b.distanceMetres || dashEnd <= dashStart) break;
          const t0 = (dashStart - a.distanceMetres) / Math.max(segmentLength, 1.0e-6);
          const t1 = (dashEnd - a.distanceMetres) / Math.max(segmentLength, 1.0e-6);
          const base = positions.length / 3;
          for (const t of [t0, t1]) {
            const nx = THREE.MathUtils.lerp(a.nx, b.nx, t);
            const nz = THREE.MathUtils.lerp(a.nz, b.nz, t);
            const normalLength = Math.max(1.0e-9, Math.hypot(nx, nz));
            const unitX = nx / normalLength;
            const unitZ = nz / normalLength;
            const centreX = THREE.MathUtils.lerp(a.x, b.x, t) + unitX * offsetMetres * metresToScene;
            const centreZ = THREE.MathUtils.lerp(a.z, b.z, t) + unitZ * offsetMetres * metresToScene;
            const y = THREE.MathUtils.lerp(a.y, b.y, t) + 0.018 * metresToScene;
            positions.push(
              centreX + unitX * halfWidth, y, centreZ + unitZ * halfWidth,
              centreX - unitX * halfWidth, y, centreZ - unitZ * halfWidth,
            );
          }
          indices.push(base, base + 2, base + 1, base + 1, base + 2, base + 3);
          cursor = dashEnd + 6;
        }
      }
      const ribbon = new THREE.BufferGeometry();
      ribbon.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
      ribbon.setIndex(indices);
      ribbon.computeVertexNormals();
      roadGeometries.push(ribbon);
      return ribbon;
    };

    for (const road of result.roads ?? []) {
      const samples = prepareRoadSamples(road.pathKm);
      if (samples.length < 2) continue;
      const surface = new THREE.Mesh(
        solidRibbon(samples, road.profile.carriagewayWidthMetres),
        road.profile.paved ? asphaltMaterial : dirtRoadMaterial,
      );
      surface.renderOrder = 3;
      roadSurfaceGroup.add(surface);
      const addMarking = (geometry: THREE.BufferGeometry, material: THREE.Material) => {
        const marking = new THREE.Mesh(geometry, material);
        marking.renderOrder = 4;
        roadMarkingGroup.add(marking);
      };
      if (road.class === "motorway") {
        addMarking(dashedRibbon(samples, 0.15, -road.profile.carriagewayWidthMetres * 0.25), whiteMarkingMaterial);
        addMarking(dashedRibbon(samples, 0.15, road.profile.carriagewayWidthMetres * 0.25), whiteMarkingMaterial);
        addMarking(solidRibbon(samples, 0.14, -0.16), yellowMarkingMaterial);
        addMarking(solidRibbon(samples, 0.14, 0.16), yellowMarkingMaterial);
      } else if (road.class === "arterial") {
        addMarking(solidRibbon(samples, 0.12, -0.14), yellowMarkingMaterial);
        addMarking(solidRibbon(samples, 0.12, 0.14), yellowMarkingMaterial);
      } else if (road.class === "collector") {
        addMarking(dashedRibbon(samples, 0.12, 0), yellowMarkingMaterial);
      }
    }
    roadSurfaceGroup.visible = false;
    roadMarkingGroup.visible = false;
    scene.add(roadSurfaceGroup, roadMarkingGroup);

    // Railways between the towns, and the airport: planner output at metre scale.
    const transportLayer = (colour: number, offset: number, extra?: THREE.MeshStandardMaterialParameters) =>
      new THREE.MeshStandardMaterial({
        color: colour,
        roughness: 0.92,
        polygonOffset: true,
        polygonOffsetFactor: offset,
        polygonOffsetUnits: offset,
        ...extra,
      });
    const transportContext = {
      metresToScene,
      worldSizeKm: result.worldSizeKm,
      terrainHeightAt,
      layer: transportLayer,
    };
    const railBuilt = buildRailways(result.railways ?? [], transportContext);
    railBuilt.group.visible = false;
    scene.add(railBuilt.group);
    const railLinesBuilt = buildRailLines(result.railLines ?? [], transportContext);
    scene.add(railLinesBuilt.group);
    const airportBuilt = result.airport ? buildAirport(result.airport, transportContext) : null;
    if (airportBuilt) scene.add(airportBuilt.group);

    // Start focused on the actual surface. The previous fixed target represented
    // 1.4 km at the default world size and made close zoom orbit empty air.
    const initialTargetHeight = terrainHeightAt(controls.target.x, controls.target.z);
    controls.target.y = initialTargetHeight + targetClearance;
    if (camera instanceof THREE.PerspectiveCamera) {
      camera.position.y = Math.max(camera.position.y, controls.target.y + minimumEyeClearance);
    }
    controls.update();

    let detailCentreX = Number.POSITIVE_INFINITY;
    let detailCentreZ = Number.POSITIVE_INFINITY;
    let detailRadiusMetres = 0;
    const localMatrix = new THREE.Matrix4();
    const localQuaternion = new THREE.Quaternion();
    const localScale = new THREE.Vector3();
    const localPosition = new THREE.Vector3();
    const localColour = new THREE.Color();
    const treeRotationAxis = new THREE.Vector3(0, 1, 0);
    // Quantised spacings form world-aligned LOD rings. A continuously changing
    // spacing makes every tree jump whenever the camera zooms; these levels
    // retain the same positions throughout each useful scale band.
    const detailSpacingForRadius = (radiusMetres: number) => {
      if (radiusMetres <= 420) return 8;
      if (radiusMetres <= 900) return 12;
      if (radiusMetres <= 1_800) return 20;
      if (radiusMetres <= 3_600) return 36;
      // 8 km / 80 m keeps the complete circular patch below the 32k
      // allocation even in a fully forested region (no directional truncation).
      return 80;
    };
    const updateDetailForest = (viewSpanScene: number, groundFootprintScale: number) => {
      const wantedRadiusMetres = THREE.MathUtils.clamp(
        viewSpanScene / metresToScene * 0.72 * groundFootprintScale,
        180,
        8_000,
      );
      const spacingMetres = detailSpacingForRadius(wantedRadiusMetres);
      const moveMetres = Math.hypot(controls.target.x - detailCentreX, controls.target.z - detailCentreZ) / metresToScene;
      const radiusChange = Math.abs(wantedRadiusMetres - detailRadiusMetres) / Math.max(1, detailRadiusMetres);
      if (moveMetres < spacingMetres * 5 && radiusChange < 0.14) return;

      detailCentreX = controls.target.x;
      detailCentreZ = controls.target.z;
      detailRadiusMetres = wantedRadiusMetres;
      const centreMetresX = (detailCentreX + 1.6) / metresToScene;
      const centreMetresZ = (detailCentreZ + 1.6) / metresToScene;
      const minCellX = Math.floor((centreMetresX - wantedRadiusMetres) / spacingMetres);
      const maxCellX = Math.ceil((centreMetresX + wantedRadiusMetres) / spacingMetres);
      const minCellZ = Math.floor((centreMetresZ - wantedRadiusMetres) / spacingMetres);
      const maxCellZ = Math.ceil((centreMetresZ + wantedRadiusMetres) / spacingMetres);
      let count = 0;
      const activeMeshes = detailMeshSets[wantedRadiusMetres <= 320 ? 0 : 1];
      const perMesh = new Array<number>(activeMeshes.length).fill(0);

      for (let cellZ = minCellZ; cellZ <= maxCellZ && count < detailTreeCapacity; cellZ += 1) {
        for (let cellX = minCellX; cellX <= maxCellX && count < detailTreeCapacity; cellX += 1) {
          const jitterX = hash01(cellX, cellZ, 31);
          const jitterZ = hash01(cellX, cellZ, 32);
          const metresX = (cellX + 0.08 + jitterX * 0.84) * spacingMetres;
          const metresZ = (cellZ + 0.08 + jitterZ * 0.84) * spacingMetres;
          const dx = metresX - centreMetresX;
          const dz = metresZ - centreMetresZ;
          if (dx * dx + dz * dz > wantedRadiusMetres * wantedRadiusMetres) continue;
          const worldX = -1.6 + metresX * metresToScene;
          const worldZ = -1.6 + metresZ * metresToScene;
          if (worldX <= -1.6 || worldX >= 1.6 || worldZ <= -1.6 || worldZ >= 1.6) continue;
          const density = sampleGrid(forestValues, worldX, worldZ) / 255;
          const excluded = sampleGrid(vegetationExclusion, worldX, worldZ) / 255;
          if (excluded > 0.12) continue;
          // Eight-metre near-field cells yield plausible closed forest density
          // while the coarser LODs deliberately thin into individual crowns.
          const probability = THREE.MathUtils.clamp((density - 0.18) * 1.45, 0, 0.96);
          if (hash01(cellX, cellZ, 33) > probability) continue;

          const terrainHeight = Math.max(0, sampleGrid(heights, worldX, worldZ) - result.stats.minElevation) * metresToScene;
          const heightScale = 0.68 + hash01(cellX, cellZ, 34) * 0.76;
          const widthScale = 0.72 + hash01(cellX, cellZ, 35) * 0.58;
          localQuaternion.setFromAxisAngle(treeRotationAxis, hash01(cellX, cellZ, 36) * Math.PI * 2);

          const species = Math.floor(hash01(cellX, cellZ, 39) * activeMeshes.length) % activeMeshes.length;
          if (perMesh[species] >= detailTreeCapacity) continue;
          localPosition.set(worldX, terrainHeight, worldZ);
          localScale.set(widthScale, heightScale, widthScale);
          localMatrix.compose(localPosition, localQuaternion, localScale);
          activeMeshes[species].setMatrixAt(perMesh[species], localMatrix);
          const tint = 0.80 + hash01(cellX, cellZ, 38) * 0.36;
          const warm = (hash01(cellX, cellZ, 37) - 0.5) * 0.10;
          localColour.setRGB(tint * (1 + warm), tint, tint * (1 - warm));
          activeMeshes[species].setColorAt(perMesh[species], localColour);
          perMesh[species] += 1;
          count += 1;
        }
      }
      for (const mesh of detailMeshes) mesh.count = 0;
      activeMeshes.forEach((mesh, index) => {
        mesh.count = perMesh[index];
        mesh.instanceMatrix.needsUpdate = true;
        if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
        // Dynamic instance matrices need fresh bounds before Three.js can cull
        // the streamed patch. Without this, all 32k slots are submitted forever.
        if (mesh.count > 0) mesh.computeBoundingSphere();
      });
    };

    // 路口工坊移植:半球底光取冷天蓝/地面暖绿;太阳直射负责阴影,颜色与
    // 强度对齐原版(暖白 1.95),投影参数随视野在 animate 中更新。
    // In a city the shaded side of a wall sees as much of the street and of the
    // facades opposite as of the sky, so its fill is a warm grey bounce, not the
    // sky's blue alone; the dark green ground colour made every shaded wall navy.
    // It also stands in for light bounced off sunlit walls and paving, which no
    // other term provides and which is most of what lights a shaded street.
    const ambient = new THREE.HemisphereLight(0xe2e4e6, 0x9a9282, 0.40);
    scene.add(ambient);
    const azimuth = THREE.MathUtils.degToRad(config.sunAzimuth);
    const elevation = THREE.MathUtils.degToRad(config.sunElevation);
    const sun = new THREE.DirectionalLight(0xfff1d6, 1.95);
    sun.color.r *= sunRelative[0] / sunStrength;
    sun.color.g *= sunRelative[1] / sunStrength;
    sun.color.b *= sunRelative[2] / sunStrength;
    sun.position.set(Math.sin(azimuth) * Math.cos(elevation) * 5, Math.sin(elevation) * 5, Math.cos(azimuth) * Math.cos(elevation) * 5);
    sun.castShadow = true;
    // `?shadowmap=N` overrides the size, for software-GL runs where 4096 is minutes a frame.
    const shadowMapSize = Number(new URLSearchParams(window.location.search).get("shadowmap")) || (isConstrainedDevice ? 1024 : 4096);
    sun.shadow.mapSize.set(shadowMapSize, shadowMapSize);
    sun.shadow.camera.near = 0.001;
    sun.shadow.camera.far = 12;
    sun.shadow.bias = -0.0003;
    sun.shadow.normalBias = 0.5 * metresToScene;
    scene.add(sun);
    scene.add(sun.target);

    const windAngle = THREE.MathUtils.degToRad(config.windDirection);
    const waterHeights = extendRim(decodeHeights(result.waterHeightDataBase64), result.meshSize);
    const waterMask = extendRim(decodeBytes(result.waterMaskBase64), result.waterDataSize);
    const waterKind = extendRim(decodeBytes(result.waterKindBase64), result.waterDataSize);
    const flowDirection = extendRim(new Int8Array(decodeBytes(result.flowDirectionBase64).buffer), result.waterDataSize, 2);
    const flowStrength = extendRim(decodeBytes(result.flowStrengthBase64), result.waterDataSize);

    // Near-field ground cover (3D grass tufts, shrubs, wildflowers) on open land.
    const groundCover = createGroundCover(metresToScene, {
      hash01,
      forest: (worldX, worldZ) => sampleGrid(forestValues, worldX, worldZ),
      excluded: (worldX, worldZ) => sampleGrid(vegetationExclusion, worldX, worldZ),
      water: (worldX, worldZ) => {
        const size = result.waterDataSize;
        const gx = THREE.MathUtils.clamp(Math.round((worldX + 1.6) / 3.2 * (size - 1)), 0, size - 1);
        const gy = THREE.MathUtils.clamp(Math.round((worldZ + 1.6) / 3.2 * (size - 1)), 0, size - 1);
        return waterMask[gy * size + gx];
      },
      // Height of the rendered triangle under this point (not the bilinear
      // surface): the mesh is coarse, and plants must sit on the faces you see.
      height: (worldX, worldZ) => {
        const last = result.meshSize - 1;
        const gx = THREE.MathUtils.clamp((worldX + 1.6) / 3.2 * last, 0, last - 1e-6);
        const gz = THREE.MathUtils.clamp((worldZ + 1.6) / 3.2 * last, 0, last - 1e-6);
        const ix = Math.floor(gx), iy = Math.floor(gz);
        const u = gx - ix, v = gz - iy;
        const at = (x: number, y: number) => Math.max(0, heights[y * result.meshSize + x] - result.stats.minElevation) * metresToScene;
        const ha = at(ix, iy), hb = at(ix, iy + 1), hc = at(ix + 1, iy + 1), hd = at(ix + 1, iy);
        return u + v <= 1 ? ha + u * (hd - ha) + v * (hb - ha) : hc + (1 - u) * (hb - hc) + (1 - v) * (hd - hc);
      },
      elevation01: (worldX, worldZ) => (sampleGrid(heights, worldX, worldZ) - result.stats.minElevation)
        / Math.max(1, result.stats.maxElevation - result.stats.minElevation),
    });
    scene.add(groundCover.group);
    // The country beyond the tile, out to the horizon (3D only: the satellite
    // view is a map sheet and ends where the data ends).
    if (cameraMode === "3d") {
      scene.add(createHorizonLand({
        heights, meshSize: result.meshSize, minElevation: result.stats.minElevation, metresToScene, map: texture,
        waterHeights, waterMask, waterMaskSize: result.waterDataSize,
      }));
    }
    const waterGeometry = new THREE.PlaneGeometry(3.2, 3.2, result.meshSize - 1, result.meshSize - 1);
    const waterPositions = waterGeometry.attributes.position as THREE.BufferAttribute;
    for (let index = 0; index < waterHeights.length; index += 1) {
      const surfaceElevation = Math.max(0, waterHeights[index] - result.stats.minElevation);
      waterPositions.setZ(index, surfaceElevation * metresToScene + metresToScene * 0.18);
    }
    waterPositions.needsUpdate = true;
    const hydrologyPixels = new Uint8Array(waterMask.length * 4);
    const flowPixels = new Uint8Array(waterMask.length * 4);
    // A river a texel or two wide is a one-pixel diagonal chain in the mask, and
    // bilinear filtering of a chain of diagonal neighbours falls below the discard
    // level between them, so the river drew as a broken dotted line. Widen every
    // river texel into its four neighbours (about 1.5 texels, near the real width
    // of a lowland river at this resolution) so the ribbon is continuous.
    const hydroSize = result.waterDataSize;
    const riverKindMax = 0.18 * 255;
    const riverMask = new Uint8Array(waterMask);
    const riverKind = new Uint8Array(waterKind);
    const riverFlow = new Uint8Array(flowStrength);
    for (let y = 0; y < hydroSize; y += 1) {
      for (let x = 0; x < hydroSize; x += 1) {
        const i = y * hydroSize + x;
        if (waterMask[i] === 0 || waterKind[i] > riverKindMax) continue;
        const spread = Math.round(Math.min(255, waterMask[i] * 1.5) * 0.9);
        const flowHere = Math.max(flowStrength[i], 96);
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const nx = x + dx, ny = y + dy;
          if (nx < 0 || ny < 0 || nx >= hydroSize || ny >= hydroSize) continue;
          const j = ny * hydroSize + nx;
          if (waterMask[j] === 0 && spread > riverMask[j]) {
            riverMask[j] = spread;
            riverKind[j] = waterKind[i];
            riverFlow[j] = flowHere;
          }
        }
      }
    }
    for (let index = 0; index < waterMask.length; index += 1) {
      hydrologyPixels[index * 4] = riverMask[index];
      hydrologyPixels[index * 4 + 1] = riverKind[index];
      hydrologyPixels[index * 4 + 2] = Math.max(riverFlow[index], flowStrength[index]);
      hydrologyPixels[index * 4 + 3] = 255;
      flowPixels[index * 4] = Math.round((flowDirection[index * 2] / 127 * 0.5 + 0.5) * 255);
      flowPixels[index * 4 + 1] = Math.round((flowDirection[index * 2 + 1] / 127 * 0.5 + 0.5) * 255);
      flowPixels[index * 4 + 2] = 128;
      flowPixels[index * 4 + 3] = 255;
    }
    const hydrologyTexture = new THREE.DataTexture(hydrologyPixels, result.waterDataSize, result.waterDataSize, THREE.RGBAFormat);
    hydrologyTexture.minFilter = THREE.LinearFilter;
    hydrologyTexture.magFilter = THREE.LinearFilter;
    hydrologyTexture.wrapS = THREE.ClampToEdgeWrapping;
    hydrologyTexture.wrapT = THREE.ClampToEdgeWrapping;
    hydrologyTexture.flipY = true;
    hydrologyTexture.needsUpdate = true;
    const flowTexture = new THREE.DataTexture(flowPixels, result.waterDataSize, result.waterDataSize, THREE.RGBAFormat);
    flowTexture.minFilter = THREE.LinearFilter;
    flowTexture.magFilter = THREE.LinearFilter;
    flowTexture.wrapS = THREE.ClampToEdgeWrapping;
    flowTexture.wrapT = THREE.ClampToEdgeWrapping;
    flowTexture.flipY = true;
    flowTexture.needsUpdate = true;
    const waterUniforms = {
      ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog),
      uTime: { value: 0 },
      uMetresToScene: { value: metresToScene },
      uWind: { value: new THREE.Vector2(Math.cos(windAngle), Math.sin(windAngle)) },
      uSunDirection: { value: sun.position.clone().normalize() },
      uHydrologyMap: { value: hydrologyTexture },
      uFlowMap: { value: flowTexture },
    };
    const waterMaterial = new THREE.ShaderMaterial({
      vertexShader: waterVertexShader,
      fragmentShader: waterFragmentShader,
      uniforms: waterUniforms,
      fog: true,
      transparent: true,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -1,
      polygonOffsetUnits: -2,
      side: THREE.DoubleSide,
    });
    const water = new THREE.Mesh(waterGeometry, waterMaterial);
    water.rotation.x = -Math.PI / 2;
    water.renderOrder = 2;
    scene.add(water);

    const weatherWind = new THREE.Vector2(Math.cos(windAngle), Math.sin(windAngle));
    const cloudUniforms = {
      uTime: { value: 0 },
      uCoverage: { value: config.cloudCoverage / 100 },
      uWind: { value: weatherWind.clone().multiplyScalar(config.cloudSpeed * 0.0006) },
      uSunColor: { value: new THREE.Color(1.0, 0.91, 0.76) },
      uShadowMode: { value: 0 },
    };
    const cloudMaterial = new THREE.ShaderMaterial({
      vertexShader: cloudVertexShader,
      fragmentShader: cloudFragmentShader,
      uniforms: cloudUniforms,
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
    });
    const cloudGeometry = new THREE.PlaneGeometry(4.4, 4.4, 1, 1);
    const clouds = new THREE.Mesh(cloudGeometry, cloudMaterial);
    clouds.rotation.x = -Math.PI / 2;
    const reliefMetres = result.stats.maxElevation - result.stats.minElevation;
    clouds.position.y = (reliefMetres + 1800) * metresToScene;
    scene.add(clouds);
    {
      const hide = new Set((new URLSearchParams(window.location.search).get("hide") ?? "").split(","));
      if (hide.has("clouds")) clouds.visible = false;
      if (hide.has("water")) water.visible = false;
      if (hide.has("forest")) trees.visible = false;
    }
    const forestHidden = new URLSearchParams(window.location.search).get("hide")?.split(",").includes("forest") ?? false;

    const shadowUniforms = {
      uTime: { value: 0 },
      uCoverage: { value: config.cloudCoverage / 100 },
      uWind: { value: weatherWind.clone().multiplyScalar(config.cloudSpeed * 0.0006) },
      uSunColor: { value: new THREE.Color(1, 1, 1) },
      uShadowMode: { value: 1 },
    };
    const shadowMaterial = new THREE.ShaderMaterial({
      vertexShader: cloudVertexShader,
      fragmentShader: cloudFragmentShader,
      uniforms: shadowUniforms,
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      blending: THREE.MultiplyBlending,
    });
    const shadowGeometry = new THREE.PlaneGeometry(3.28, 3.28, 1, 1);
    const cloudShadows = new THREE.Mesh(shadowGeometry, shadowMaterial);
    cloudShadows.rotation.x = -Math.PI / 2;
    cloudShadows.position.y = (reliefMetres + 35) * metresToScene;
    cloudShadows.renderOrder = 1;
    cloudShadows.visible = cameraMode === "satellite";
    scene.add(cloudShadows);

    const resize = () => {
      const width = Math.max(1, host.clientWidth);
      const height = Math.max(1, host.clientHeight);
      const aspect = width / height;
      if (camera instanceof THREE.PerspectiveCamera) {
        camera.aspect = aspect;
      } else {
        const halfHeight = 1.7;
        camera.left = -halfHeight * aspect;
        camera.right = halfHeight * aspect;
        camera.top = halfHeight;
        camera.bottom = -halfHeight;
      }
      camera.updateProjectionMatrix();
      renderer.setSize(width, height, false);
      if (composer && "setSize" in composer) {
        (composer as unknown as { setSize: (w: number, h: number) => void }).setSize(width, height);
      }
    };
    const observer = new ResizeObserver(resize);
    observer.observe(host);
    resize();

    const clock = new THREE.Clock();
    const cameraDirection = new THREE.Vector3();
    const shadowCentre = new THREE.Vector3();
    const shadowForward = new THREE.Vector3();
    const shadowRight = new THREE.Vector3().crossVectors(new THREE.Vector3(0, 1, 0), SUN_DIR).normalize();
    const shadowUp = new THREE.Vector3().crossVectors(SUN_DIR, shadowRight).normalize();
    let worldTime = 0;
    let frame = 0;
    let handledFocusNonce = 0;
    // Dev-only: counts settled frames for the automation's ready marker.
    const shotState = { applied: false, settled: 0, frames: 0, reported: false, startedAt: performance.now() };
    let frameCounter = 0;
    let mountFrames = 0;
    let mountMarked = false;
    const animate = () => {
      const delta = clock.getDelta();
      worldTime += delta;
      const weatherFront = Math.sin(worldTime * 0.035 + config.seed * 0.0017);
      const gust = 0.82 + Math.sin(worldTime * 0.21 + config.seed * 0.013) * 0.18;
      const liveCoverage = THREE.MathUtils.clamp(config.cloudCoverage / 100 + weatherFront * 0.11, 0, 1);
      cloudUniforms.uTime.value += delta;
      cloudUniforms.uCoverage.value = liveCoverage;
      cloudUniforms.uWind.value.copy(weatherWind).multiplyScalar(config.cloudSpeed * 0.0006 * gust);
      shadowUniforms.uTime.value = cloudUniforms.uTime.value;
      shadowUniforms.uCoverage.value = liveCoverage;
      shadowUniforms.uWind.value.copy(cloudUniforms.uWind.value);
      waterUniforms.uTime.value += delta;
      const liveAzimuth = azimuth + worldTime * 0.0015;
      const liveElevation = elevation + Math.sin(worldTime * 0.012) * 0.035;
      sun.position.set(
        Math.sin(liveAzimuth) * Math.cos(liveElevation) * 5,
        Math.sin(liveElevation) * 5,
        Math.cos(liveAzimuth) * Math.cos(liveElevation) * 5,
      );
      sun.intensity = 3.4 * sunStrength * (1.0 - liveCoverage * 0.28);
      // The sun that lights the scene and fills the sky, not the configured one.
      waterUniforms.uSunDirection.value.copy(SUN_DIR);
      // City-focus jumps: reposition the orbit target and set the viewing
      // distance so the requested span fills the frame.  Handled before
      // controls.update() so the orbit math adopts the new target at once.
      const shotSpec = shotRef.current;
      const focusRequest = cityFocusRef.current;
      if (focusRequest && focusRequest.nonce !== handledFocusNonce) {
        handledFocusNonce = focusRequest.nonce;
        if (roam?.active) setRoam(false);
        const fx = (focusRequest.xKm - cityHalfExtentKm) * kilometreToScene;
        const fz = (focusRequest.yKm - cityHalfExtentKm) * kilometreToScene;
        const fy = terrainHeightAt(fx, fz);
        controls.target.set(fx, fy + targetClearance, fz);
        if (camera instanceof THREE.PerspectiveCamera) {
          const distance = focusRequest.spanKm * 1000 * metresToScene
            / (2 * Math.tan(THREE.MathUtils.degToRad(camera.fov * 0.5)));
          const direction = camera.position.clone().sub(controls.target);
          if (direction.lengthSq() < 1e-9) direction.set(0.7, 0.55, 0.7);
          // Audit views: look along an explicit pitch/azimuth instead of the
          // current orbit direction (90 degrees is straight down).
          if (focusRequest.pitchDeg !== undefined) {
            const pitch = THREE.MathUtils.degToRad(Math.min(89.5, focusRequest.pitchDeg));
            const bearing = THREE.MathUtils.degToRad(focusRequest.azimuthDeg ?? 200);
            direction.set(Math.cos(pitch) * Math.sin(bearing), Math.sin(pitch), Math.cos(pitch) * Math.cos(bearing));
          }
          camera.position.copy(controls.target).add(direction.setLength(distance));
        } else {
          const ortho = camera as THREE.OrthographicCamera;
          ortho.zoom = 3.4 / Math.max(1e-6, focusRequest.spanKm * 1000 * metresToScene);
          ortho.updateProjectionMatrix();
          camera.position.set(fx, fy + 5.2, fz + 0.001);
        }
      }
      if (shotSpec?.camera && !shotState.applied && camera instanceof THREE.PerspectiveCamera) {
        shotState.applied = true;
        const place = (point: [number, number, number]) => {
          const camSpec = shotSpec.camera!;
          let worldX: number;
          let worldZ: number;
          if (camSpec.city !== undefined) {
            const frame = result.modernCities?.[camSpec.city]?.frame;
            if (!frame) return null;
            const localX = point[0] * metresToScene;
            const localZ = point[2] * metresToScene;
            const cos = Math.cos(frame.rotationRadians);
            const sin = Math.sin(frame.rotationRadians);
            worldX = (frame.origin.x_km - cityHalfExtentKm) * kilometreToScene + localX * cos - localZ * sin;
            worldZ = (frame.origin.y_km - cityHalfExtentKm) * kilometreToScene + localX * sin + localZ * cos;
          } else {
            worldX = (point[0] - cityHalfExtentKm) * kilometreToScene;
            worldZ = (point[2] - cityHalfExtentKm) * kilometreToScene;
          }
          return new THREE.Vector3(worldX, terrainHeightAt(worldX, worldZ) + point[1] * metresToScene, worldZ);
        };
        const eye = place(shotSpec.camera.pos);
        const look = place(shotSpec.camera.target);
        if (eye && look) {
          camera.up.set(0, 1, 0);
          camera.position.copy(eye);
          camera.lookAt(look);
          camera.updateMatrixWorld(true);
          controls.target.copy(look);
          const mode = shotSpec.camera.mode ?? "orbit";
          if (mode === "orbit") controls.update();
          else if (roam) {
            if (roam.active) roam.exit();
            roam.enter(mode === "walk");
            controls.enabled = false;
            refreshRoamUi();
          }
        }
      }
      if (roam?.active) {
        // The roam camera moves the camera itself; the orbit-centred systems
        // below (planes, detail streaming, shadows, LOD) follow its ground target.
        roam.update(delta);
        controls.target.copy(roam.groundTarget);
      } else {
        controls.update();
      }
      if (camera instanceof THREE.PerspectiveCamera) {
        // Keep the orbit focus attached to the terrain while panning, and keep
        // the eye above the sampled surface. This is collision against the same
        // height field as the rendered mesh, not an arbitrary altitude floor.
        controls.target.x = THREE.MathUtils.clamp(
          controls.target.x,
          -terrainHalfExtent + terrainSampleMargin,
          terrainHalfExtent - terrainSampleMargin,
        );
        controls.target.z = THREE.MathUtils.clamp(
          controls.target.z,
          -terrainHalfExtent + terrainSampleMargin,
          terrainHalfExtent - terrainSampleMargin,
        );
        controls.target.y = terrainHeightAt(controls.target.x, controls.target.z) + targetClearance;
        const eyeTerrainHeight = terrainHeightAt(camera.position.x, camera.position.z);
        if (camera.position.y < eyeTerrainHeight + minimumEyeClearance) {
          camera.position.y = eyeTerrainHeight + minimumEyeClearance;
        }
        const distance = camera.position.distanceTo(controls.target);
        // Depth precision goes with the near plane: a step of about
        // z² / (near · 2²⁴). At distance / 900 a street seen from a kilometre
        // resolved only 6 cm, coarser than the centimetres between kerb,
        // footway and plot, and they flickered as the zoom changed. At
        // distance / 300 it is 2 cm there, and the eye, which already collides
        // with the terrain, clips only what is within a three-hundredth of its
        // orbit distance (3 m at a kilometre).
        const wantedNear = THREE.MathUtils.clamp(
          distance / 300,
          0.05 * metresToScene,
          40 * metresToScene,
        );
        // The far plane is the horizon, always: the atmosphere ends the view, not
        // the frustum (depth precision is set by the near plane alone).
        const wantedFar = 30;
        if (
          Math.abs(camera.near - wantedNear) / wantedNear > 0.12
          || Math.abs(camera.far - wantedFar) / wantedFar > 0.12
        ) {
          camera.near = wantedNear;
          camera.far = wantedFar;
          camera.updateProjectionMatrix();
        }
      } else {
        // OrbitControls permits unrestricted panning by design. Keep the
        // orthographic satellite cursor inside the generated tile so an
        // extreme zoom cannot reveal an empty canvas beside the terrain.
        controls.target.x = THREE.MathUtils.clamp(
          controls.target.x,
          -terrainHalfExtent + terrainSampleMargin,
          terrainHalfExtent - terrainSampleMargin,
        );
        controls.target.z = THREE.MathUtils.clamp(
          controls.target.z,
          -terrainHalfExtent + terrainSampleMargin,
          terrainHalfExtent - terrainSampleMargin,
        );
        controls.target.y = terrainHeightAt(controls.target.x, controls.target.z) + targetClearance;
      }
      const viewSpanScene = camera instanceof THREE.OrthographicCamera
        ? 3.4 / camera.zoom
        : camera.position.distanceTo(controls.target) * Math.tan(THREE.MathUtils.degToRad(camera.fov * 0.5)) * 2;
      camera.getWorldDirection(cameraDirection);
      const groundFootprintScale = camera instanceof THREE.PerspectiveCamera
        ? Math.min(3, 1 / Math.max(0.34, Math.abs(cameraDirection.y)))
        : 1;
      const viewSpanMetres = viewSpanScene * sceneToMetres;
      // Wheel zoom is multiplicative by nature (constant fraction per tick),
      // which is the only way an 80 km → 1.2 m range stays traversable.  The
      // per-tick fraction eases smoothly with the current framing instead of
      // stepping between hard tiers: brisk at regional range, fine in a
      // neighbourhood, so zooming always feels like one continuous gesture.
      const zoomT = THREE.MathUtils.clamp(
        (Math.log10(Math.max(viewSpanMetres, 1)) - Math.log10(2_000))
          / (Math.log10(20_000) - Math.log10(2_000)),
        0, 1,
      );
      controls.zoomSpeed = 1.0 + zoomT * 2.0;
      // Near and regional vegetation overlap for a short band and cross-fade
      // instead of replacing one another at a single threshold. The overlap
      // keeps a tree stand visually stable while the user continuously zooms.
      const detailTreeFade = smoothFadeIn(viewSpanMetres, 3_200, 7_200);
      const regionalTreeFade = smoothFadeOut(viewSpanMetres, 3_800, 19_000);
      const showDetailTrees = detailTreeFade > 0.001;
      for (const mesh of detailMeshes) mesh.visible = showDetailTrees && !forestHidden;
      fadeMaterial(detailCrownMaterial, detailTreeFade);
      // Do not draw the sparse regional markers over the detailed trees at
      // full strength: they are deliberately blended in the overlap band.
      trees.visible = regionalTreeFade > 0.001;
      fadeMaterial(treeMaterial, regionalTreeFade);
      if (showDetailTrees) updateDetailForest(viewSpanScene, groundFootprintScale);
      const cropSpanMetres = viewSpanScene / metresToScene * groundFootprintScale;
      const cropRowFade = smoothFadeIn(cropSpanMetres, 380, 2_450);
      const cropPlantFade = smoothFadeIn(cropSpanMetres, 230, 760);
      const showCropRows = cropRowFade > 0.001;
      const showCropPlants = cropPlantFade > 0.001;
      cropRows.visible = showCropRows;
      fadeMaterial(cropRowMaterial, cropRowFade);
      for (const mesh of cropPlantMeshes) {
        mesh.visible = showCropPlants;
      }
      for (const material of [grassMaterial, wheatMaterial, wheatHeadMaterial, cornMaterial, cornLeafMaterial, cornCobMaterial, kernelMaterial]) {
        fadeMaterial(material, cropPlantFade);
      }
      if (showCropRows || showCropPlants) updateCropDetail(viewSpanScene, groundFootprintScale);
      groundCover.setFade(smoothFadeIn(cropSpanMetres, 320, 780));
      groundCover.update(viewSpanScene, groundFootprintScale, controls.target.x, controls.target.z);
      // The baked satellite surface remains the far LOD. Vector ribbons only
      // take over when their real metre widths can occupy useful screen pixels.
      const roadSurfaceFade = smoothFadeIn(viewSpanMetres, 7_500, 18_000);
      const roadMarkingFade = smoothFadeIn(viewSpanMetres, 1_800, 5_500);
      // City masses become visible well before neighbourhood scale so a
      // zoom toward a settlement reveals towers while they still share the
      // frame with the regional terrain.  Streets wait until road widths
      // resolve to a handful of pixels.  Both thresholds are real metres.
      const cityFade = smoothFadeIn(viewSpanMetres, 9_000, 26_000);
      const cityStreetFade = smoothFadeIn(viewSpanMetres, 650, 7_500);
      roadSurfaceGroup.visible = roadSurfaceFade > 0.001;
      railBuilt.group.visible = roadSurfaceFade > 0.001;
      railLinesBuilt.group.visible = roadSurfaceFade < 0.999;
      roadMarkingGroup.visible = roadMarkingFade > 0.001;
      cityStreetGroup.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      cityDetailGroup.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      // The legacy metre-scale city (striped boxes, lane lattice) is retired: cities
      // are drawn by CityViewer from the Rust city-scene. Kept hidden, not deleted, so
      // the terrain view stays untouched.
      cityGroup.visible = false;
      cityArchitectureGroup.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      facadeWindows.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      cityParcelGroup.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      cityRiverGroup.visible = false; // legacy renderer, retired: the Rust city layer draws cities
      fadeMaterial(asphaltMaterial, roadSurfaceFade);
      fadeMaterial(dirtRoadMaterial, roadSurfaceFade);
      fadeMaterial(whiteMarkingMaterial, roadMarkingFade);
      fadeMaterial(yellowMarkingMaterial, roadMarkingFade);
      for (const material of facadeVariants) fadeMaterial(material, cityFade);
      fadeMaterial(cityGroundMaterial, cityFade);
      fadeMaterial(facadeWindowMaterial, cityFade);
      for (const material of Object.values(cityStreetMaterials)) fadeMaterial(material, cityStreetFade);
      fadeMaterial(citySidewalkMaterial, cityStreetFade);
      for (const material of Object.values(cityDetailMaterials)) fadeMaterial(material, cityStreetFade);
      fadeMaterial(compoundWallMaterial, cityFade);
      fadeMaterial(compoundCapMaterial, cityFade);
      fadeMaterial(compoundGateMaterial, cityFade);
      fadeMaterial(balconyMaterial, cityFade);
      fadeMaterial(podiumMaterial, cityFade);
      fadeMaterial(facadeDetailMaterial, cityFade);
      for (const material of cityFacadeMaterials) fadeMaterial(material, cityFade);
      for (const material of citySignalMaterials) fadeMaterial(material, cityFade);
      for (const material of cityTreeMaterials) fadeMaterial(material, cityFade);
      for (const material of Object.values(cityParcelMaterials)) fadeMaterial(material, cityFade);
      fadeMaterial(cityRiverMaterial, cityFade);
      // 路口工坊移植:天空穹顶跟随相机并推进云漂移;雾距随视野缩放,远景
      // 融进天穹地平线色;太阳阴影相机贴着轨道目标,低频刷新投影。
      skyUniforms.uTime.value = worldTime;
      lens?.update(worldTime);
      if (cityLayer?.update(worldTime, camera.position.distanceTo(controls.target) * sceneToMetres, camera)) {
        // City shadow casters changed tier: redraw the shadow map now rather
        // than waiting for the periodic refresh.
        renderer.shadowMap.needsUpdate = true;
      }
      // Contact occlusion is a 0.8 m effect: beyond a kilometre of view it is
      // invisible, and it costs a second scene render plus full-screen passes.
      if (gtaoPassRef) {
        const wantAo = viewSpanMetres < 1500 && !aoOff;
        if (gtaoPassRef.enabled !== wantAo) gtaoPassRef.enabled = wantAo;
      }
      stepCityMount(delta);
      updateCityMasses();
      streamCityTiles(worldTime);
      if (perfEnabled) {
        if (cityLayer) {
          const lod = cityLayer.lodStats();
          perfTiming("lodInstances", lod.instances);
          perfTiming("lodHiddenStatics", lod.hiddenStatics);
        }
        perfTiming("viewSpanM", viewSpanMetres);
        perfTiming("roam", roam?.active ? (roam.walking ? 2 : 1) : 0);
        perfTiming("camXm", camera.position.x * sceneToMetres);
        perfTiming("camYm", camera.position.y * sceneToMetres);
        perfTiming("camZm", camera.position.z * sceneToMetres);
        perfTiming("groundYm", terrainHeightAt(camera.position.x, camera.position.z) * sceneToMetres);
      }
      skyDome.position.copy(camera.position);
      // The dome must sit inside the far plane or the frustum clips it away and
      // the sky renders as black.
      skyDome.scale.setScalar(Math.max(1e-6, camera.far * 0.9 / 9000));
      skyUniforms.uCameraHeight.value = Math.max(2, camera.position.y * sceneToMetres);
      skyUniforms.uCoverage.value = liveCoverage;
      let shadowSpan = THREE.MathUtils.clamp(viewSpanScene * 0.85, 40 * metresToScene, 1.5);
      shadowCentre.copy(controls.target);
      if (roam?.active) {
        // On foot or flying low, the point the view ray meets the ground is far
        // down the street, and a shadow map fitted round it spends its texels on
        // a district: the tree overhead and the kerb underfoot got a smear, or
        // nothing. Fit it to the ground in front of the eye instead, wider with
        // height, so a walker gets centimetre texels where they are looking.
        const eyeAboveGround = Math.max(0, camera.position.y - terrainHeightAt(camera.position.x, camera.position.z));
        const nearSpan = Math.max(90 * metresToScene, eyeAboveGround * 3);
        if (nearSpan < shadowSpan) {
          shadowSpan = nearSpan;
          shadowForward.set(cameraDirection.x, 0, cameraDirection.z);
          if (shadowForward.lengthSq() > 1e-8) shadowForward.normalize();
          shadowCentre.copy(camera.position).addScaledVector(shadowForward, shadowSpan * 0.62);
          shadowCentre.y = terrainHeightAt(shadowCentre.x, shadowCentre.z);
        }
      }
      {
        // Move the map in whole texels, or every edge crawls as the eye moves.
        const texel = (shadowSpan * 2) / sun.shadow.mapSize.x;
        const along = shadowCentre.dot(SUN_DIR);
        const right = Math.round(shadowCentre.dot(shadowRight) / texel) * texel;
        const up = Math.round(shadowCentre.dot(shadowUp) / texel) * texel;
        shadowCentre.set(0, 0, 0).addScaledVector(SUN_DIR, along).addScaledVector(shadowRight, right).addScaledVector(shadowUp, up);
        // Enough offset along the normal to clear two texels of acne, and no
        // more: half a metre lifted every shadow off the thing that cast it.
        sun.shadow.normalBias = Math.max(0.03 * metresToScene, texel * 2.2);
      }
      sun.target.position.copy(shadowCentre);
      sun.position.copy(shadowCentre).addScaledVector(SUN_DIR, shadowSpan * 2.5 + 0.05);
      sun.shadow.camera.left = -shadowSpan;
      sun.shadow.camera.right = shadowSpan;
      sun.shadow.camera.top = shadowSpan;
      sun.shadow.camera.bottom = -shadowSpan;
      sun.shadow.camera.near = 0.0001;
      sun.shadow.camera.far = shadowSpan * 6 + 0.2;
      // The depth bias is a fraction of the depth range, which is kilometres (the
      // light stands far back to catch every tower): a fixed fraction was over a
      // metre, and nothing touched its own shadow. Two texels of depth instead.
      sun.shadow.bias = -((shadowSpan * 2) / sun.shadow.mapSize.x) * 2 / sun.shadow.camera.far;
      sun.shadow.camera.updateProjectionMatrix();
      terrainShadowUniforms.uSunViewDir.value.copy(SUN_DIR).transformDirection(camera.matrixWorldInverse);
      requestNearbyCity();
      if (streetProbe && skyEnvironment) {
        const eyeHeightM = (camera.position.y - terrainHeightAt(camera.position.x, camera.position.z)) * sceneToMetres;
        const local = streetProbe.update(
          Boolean(roam?.active) && eyeHeightM < 60 && cameraMode === "3d",
          camera.position, 18 * metresToScene, 0.3 * metresToScene, 30, worldTime,
        );
        const environment = local ?? skyEnvironment;
        if (scene.environment !== environment) {
          scene.environment = environment;
          // The probe holds the real bounce off walls and ground, so the hemisphere
          // light that stood in for it steps back, but not out: one probe speaks
          // for the whole view, and taken under a tree it is darker than the
          // street beyond the tree is.
          scene.environmentIntensity = local ? 1.15 : 1.0;
          ambient.intensity = local ? 0.30 : 0.40;
        }
      }
      frameCounter += 1;
      // Redrawn at intervals, not per frame; oftener while the eye itself moves.
      if (frameCounter % (roam?.active ? 10 : 45) === 1) renderer.shadowMap.needsUpdate = true;
      framePerf.begin();
      if (composer && cameraMode === "3d") {
        (composer as unknown as { render: () => void }).render();
      } else {
        renderer.render(scene, camera);
      }
      framePerf.end();
      if (!mountMarked && (mountFrames += 1) >= 3) { mountMarked = true; markMountFinished(); }
      if (shotSpec && !shotState.reported) {
        shotState.frames += 1;
        const focusWanted = cityFocusRef.current?.nonce ?? 0;
        const arrived = (shotSpec.camera ? shotState.applied : true) && handledFocusNonce === focusWanted;
        const pending = cityStreamers.reduce((sum, streamer) => sum + (streamer ? streamer.pending() : 0), 0);
        shotState.settled = arrived && pending === 0 ? shotState.settled + 1 : 0;
        const waitedSec = (performance.now() - shotState.startedAt) / 1000;
        const timedOut = waitedSec > (shotSpec.tileTimeoutSec ?? 240);
        if (shotState.settled >= (shotSpec.settleFrames ?? 6) || (timedOut && arrived)) {
          shotState.reported = true;
          const mounted = cityStreamers.map((streamer) => (streamer ? streamer.summary() : null));
          onShotReadyRef.current?.({
            frames: shotState.frames,
            waitedSec: Number(waitedSec.toFixed(1)),
            timedOut,
            camera: {
              xm: camera.position.x * sceneToMetres,
              ym: camera.position.y * sceneToMetres,
              zm: camera.position.z * sceneToMetres,
              groundYm: terrainHeightAt(camera.position.x, camera.position.z) * sceneToMetres,
              roam: roam?.active ? (roam.walking ? "walk" : "fly") : "orbit",
            },
            streamers: mounted,
            wholeCityMounted: Boolean(cityLayer),
            render: { calls: renderer.info.render.calls, triangles: renderer.info.render.triangles, geometries: renderer.info.memory.geometries, textures: renderer.info.memory.textures },
            webgl2: renderer.capabilities.isWebGL2,
            composer: Boolean(composer && cameraMode === "3d"),
          });
        }
      }
      if (perfEnabled) {
        // Headless captures: a compositor screenshot never lands while software GL
        // saturates the main thread, so copy the canvas in the task that drew it.
        const w = window as unknown as { __SNAP__?: boolean; __SNAPSHOT__?: string };
        if (w.__SNAP__) {
          w.__SNAPSHOT__ = renderer.domElement.toDataURL("image/png");
          w.__SNAP__ = false;
        }
      }
      frame = requestAnimationFrame(animate);
    };
    animate();

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      cityMountRef.current = null;
      framePerf.dispose();
      window.removeEventListener("keydown", onRoamKey);
      roam?.dispose();
      roamUi?.root.remove();
      abandonCityMount();
      cityWarmTarget?.dispose();
      cityLayer?.dispose();
      for (const mass of cityMasses) {
        if (!mass) continue;
        scene.remove(mass.mesh);
        if (mass.water) scene.remove(mass.water);
        mass.dispose();
      }
      controls.dispose();
      texture.dispose();
      geometry.dispose();
      terrainMaterial.dispose();
      groundCover.dispose();
      regionalSet.dispose();
      for (const set of detailSets) set.dispose();
      cropRowGeometry.dispose();
      cropRowMaterial.dispose();
      wheatStemGeometry.dispose();
      wheatHeadGeometry.dispose();
      cornStemGeometry.dispose();
      cornLeafGeometry.dispose();
      cornCobGeometry.dispose();
      kernelGeometry.dispose();
      grassGeometry.dispose();
      wheatMaterial.dispose();
      wheatHeadMaterial.dispose();
      cornMaterial.dispose();
      cornLeafMaterial.dispose();
      cornCobMaterial.dispose();
      kernelMaterial.dispose();
      grassMaterial.dispose();
      for (const buildingGeometry of buildingGeometries) buildingGeometry.dispose();
      for (const mergedGeometry of mergedBuildingGeometries) mergedGeometry.dispose();
      for (const material of facadeVariants) material.dispose();
      for (const material of citySurfaceMats.values()) { material.map?.dispose(); material.normalMap?.dispose(); material.dispose(); }
      for (const texture of cityFacadeTextures) texture.dispose();
      facadeWindowGeometry.dispose();
      facadeWindowMaterial.dispose();
      for (const geometry of cityDetailMergedGeometries) geometry.dispose();
      for (const material of Object.values(cityDetailMaterials)) material.dispose();
      for (const geometry of cityArchitectureMergedGeometries) geometry.dispose();
      for (const material of cityFacadeMaterials) material.dispose();
      for (const geometry of citySignalGeometries) geometry.dispose();
      for (const material of citySignalMaterials) material.dispose();
      for (const geometry of cityTreeGeometries) geometry.dispose();
      for (const material of cityTreeMaterials) material.dispose();
      compoundWallMaterial.dispose();
      compoundCapMaterial.dispose();
      compoundGateMaterial.dispose();
      balconyMaterial.dispose();
      podiumMaterial.dispose();
      facadeDetailMaterial.dispose();
      for (const cityStreetGeometry of cityStreetGeometries) cityStreetGeometry.dispose();
      citySidewalkMaterial.dispose();
      for (const material of Object.values(cityStreetMaterials)) material.dispose();
      for (const texture of citySurfaceTextures) texture.dispose();
      for (const cityParcelGeometry of cityParcelMergedGeometries) cityParcelGeometry.dispose();
      for (const material of Object.values(cityParcelMaterials)) material.dispose();
      for (const cityRiverGeometry of cityRiverGeometries) cityRiverGeometry.dispose();
      cityRiverMaterial.dispose();
      for (const roadGeometry of roadGeometries) roadGeometry.dispose();
      for (const built of [railBuilt, railLinesBuilt, airportBuilt]) {
        if (!built) continue;
        for (const geometry of built.geometries) geometry.dispose();
        for (const material of built.materials) material.dispose();
        scene.remove(built.group);
      }
      asphaltMaterial.dispose();
      dirtRoadMaterial.dispose();
      whiteMarkingMaterial.dispose();
      yellowMarkingMaterial.dispose();
      waterGeometry.dispose();
      waterMaterial.dispose();
      hydrologyTexture.dispose();
      flowTexture.dispose();
      cloudGeometry.dispose();
      cloudMaterial.dispose();
      shadowGeometry.dispose();
      shadowMaterial.dispose();
      streetProbe?.dispose();
      renderer.dispose();
      // A browser keeps a limited number of live contexts (and their memory) per page;
      // on a phone a view switch must hand the old one back.
      if (isConstrainedDevice) renderer.forceContextLoss();
      renderer.domElement.remove();
    };
  };

  // Building the scene allocates most of the page's memory, so on a phone it is the
  // step that gets the tab killed. A marker written before and cleared once frames
  // are drawn lets the next load start in safe mode (see platform.ts); a failure that
  // can be caught is shown instead of leaving a blank view.
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    setMountError(null);
    markMountStarted();
    try {
      return mountTerrain(host);
    } catch (error) {
      console.error("[terrain3d] mount failed", error);
      host.replaceChildren();
      markMountFinished();
      setMountError(error instanceof Error ? error.message : String(error));
      return undefined;
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [result, cameraMode, config.cloudCoverage, config.cloudSpeed, config.haze, config.sunAzimuth, config.sunElevation, config.windDirection]);

  return (
    <div ref={hostRef} className="terrain-3d">
      {mountError ? (
        <div className="mount-error" role="alert">
          <strong>3D 视图无法在此设备上启动</strong>
          <span>{mountError}</span>
          <small>可切换到「动态卫星」或分析图层查看同一片地貌，或在设置中降低网格后重新生成。</small>
        </div>
      ) : null}
    </div>
  );
}
