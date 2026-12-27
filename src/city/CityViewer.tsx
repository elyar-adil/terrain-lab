/**
 * The city viewer.
 *
 * A standalone renderer for one `CityScene`, used to look at the city on its own
 * without the terrain payload. That is a deliberate division: the city scene is a
 * flat local frame, and everything in it is derived and finished, so a view of it
 * answers "is the city right" without a hundred megabytes of heightfield in the
 * way. It is also the harness the visual audit drives, which is why the camera is
 * addressable from the URL rather than only from the mouse — a defect has to be
 * reproducible to be fixed.
 */

import { useEffect, useRef, useState } from "react";
import * as THREE from "three";

import {
  type CityHandles,
  type CityScene,
  type MaterialCatalogue,
  RIVER_GROUND_ORDER,
  buildCityScene,
  createMaterials,
  setSignalLenses,
  decodeFloats,
  foliageMaskTexture,
} from "./cityScene";
import { CityLod } from "./cityLod";
import { framingFromQuery } from "./cameraParam";
import { createPost } from "./post";
import { installUniqueTrees } from "../trees/plant";
import { GrassShells, applyGrassFur } from "./grassFur";
import {
  SKY_FOG,
  SUN_DIR,
  bakeSkyEnvironment,
  createFog,
  createLighting,
  createSky,
} from "./sky";

declare global {
  interface Window {
    __CITY_READY__?: boolean;
    __CITY_DIAGNOSTICS__?: Record<string, unknown>;
  }
}

/**
 * A named viewpoint.
 *
 * Each is chosen to make one class of defect *visible*. Framing a city from a
 * single hero angle hides half of what can be wrong, which is why the previous
 * attempts at this looked fine and were not.
 */
export interface CameraPreset {
  name: string;
  /** Where the camera is, in city-local metres. */
  position: [number, number, number];
  /** What it looks at, in city-local metres. */
  target: [number, number, number];
  fov: number;
  /** Shadow frustum radius, metres. */
  radius: number;
}

export const PRESETS: Record<string, CameraPreset> = {
  /** A street-level view down an avenue: the test for markings, kerbs, trees,
   *  shopfronts, traffic and sky all at once. */
  street: { name: "street", position: [-52, 6.5, 96], target: [24, 3.0, -10], fov: 55, radius: 120 },
  /** From a traffic-light height at a junction: the test for the box, the
   *  crossings, the stop lines, the signal heads and the guide markings. */
  junction: { name: "junction", position: [22, 9, 40], target: [-4, 1.2, -4], fov: 48, radius: 90 },
  /** Looking up a tower from its base: the test for the facade tile's storey
   *  rhythm, the podium, the balcony stack and the roofscape. */
  tower: { name: "tower", position: [70, 4, 74], target: [6, 42, 6], fov: 62, radius: 150 },
  /** A raised three-quarter view: the test for massing, roof forms, block
   *  structure and whether the skyline has any shape at all. */
  aerial: { name: "aerial", position: [430, 300, 430], target: [0, 12, 0], fov: 40, radius: 620 },
  /** A low oblique view across a district: street walls, roofs and lawns together. */
  district: { name: "district", position: [-150, 38, 210], target: [20, 14, -20], fov: 52, radius: 380 },
  /** The whole city from outside: the test for the extent, the silhouette
   *  against the sky, and the fog reading as air rather than as paper. */
  skyline: {
    name: "skyline",
    position: [-980, 190, 1180],
    target: [0, 40, 0],
    fov: 34,
    radius: 900,
  },
};

/** A plain ground plane, so the city is not floating in a void. */
function createGround(extent: number): THREE.Mesh {
  // Far larger than the fog reach: the edge must dissolve into haze, never show as a square.
  const size = Math.max(24000, extent * 24);
  const geometry = new THREE.PlaneGeometry(size, size, 1, 1);
  geometry.rotateX(-Math.PI / 2);
  const material = applyGrassFur(
    new THREE.MeshStandardMaterial({
      color: 0x5f6d47,
      roughness: 1,
      metalness: 0,
    }),
  );
  const ground = new THREE.Mesh(geometry, material);
  ground.name = "ground";
  ground.receiveShadow = true;
  ground.renderOrder = RIVER_GROUND_ORDER; // under the river valley, which clears depth after it
  ground.position.y = -0.45; // well below the roadbed: at 100 m+ a 5 cm gap is lost in the depth buffer
  return ground;
}

function aspectOf(scene: CityScene): number {
  const [minX, minZ, maxX, maxZ] = scene.extentM;
  return Math.max(1, Math.max(maxX - minX, maxZ - minZ));
}

export interface CityViewerProps {
  scene: CityScene;
  preset?: string;
  onReady?: (diagnostics: Record<string, unknown>) => void;
}

export function CityViewer({ scene, preset = "street", onReady }: CityViewerProps) {
  const mount = useRef<HTMLDivElement | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const host = mount.current;
    if (!host) return;
    let disposed = false;
    let teardown: (() => void) | null = null;

    try {
      const base = PRESETS[preset] ?? PRESETS.street;
      const chosen: CameraPreset = framingFromQuery(base);
      const extent = aspectOf(scene);
      // `?cheap=1` trades the environment bake and the shadow resolution for
      // speed. The headless audit runs on SwiftShader, where a PMREM bake and a
      // 2k shadow map cost tens of seconds each, so an iteration loop that keeps
      // them is an iteration loop nobody runs. Framing, geometry, materials and
      // tone are all still exercised; only the two slowest effects are reduced.
      const cheap = new URLSearchParams(window.location.search).get("cheap") === "1";
      const mark = (stage: string) => {
        if (cheap) console.log(`[city] ${stage}`);
      };
      mark("begin");

      const renderer = new THREE.WebGLRenderer({
        antialias: !cheap,
        // A city is mostly high-frequency detail: thin lane lines, railings,
        // wires, leaf cards. Without this the whole image crawls, and no amount
        // of texture quality survives it.
        powerPreference: "high-performance",
        preserveDrawingBuffer: true,
      });
      renderer.setPixelRatio(cheap ? 1 : Math.min(2, window.devicePixelRatio || 1));
      /**
       * Size from the window, not from the container.
       *
       * The container is laid out by React *after* this effect runs, so reading
       * its box here gets a value that is about to change, and the canvas is then
       * resized out from under a frame that has already been composed. Measuring
       * the window instead removes the dependency entirely, and for a viewer
       * that always fills the page it is also simply the correct box.
       */
      const viewportSize = () => ({
        width: Math.max(1, window.innerWidth),
        height: Math.max(1, window.innerHeight),
      });
      const initial = viewportSize();
      renderer.setSize(initial.width, initial.height);
      // The GL context, for the diagnostics. A screenshot that fills only part of
      // the window is indistinguishable from a scene problem unless the drawing
      // buffer and the viewport can be read directly.
      const gl = renderer.getContext();
      renderer.outputColorSpace = THREE.SRGBColorSpace;
      // ACES is the filmic curve. It rolls highlights off instead of clipping
      // them, which is the difference between a sunlit white render and a
      // blown-out white hole.
      renderer.toneMapping = THREE.ACESFilmicToneMapping;
      // Slightly under 1: the palette is physical albedo, and physical albedo
      // under a correct sun needs a little headroom, not a boost.
      renderer.toneMappingExposure = 0.95;
      renderer.shadowMap.enabled = true;
      // PCFSoftShadowMap is deprecated and silently falls back to PCF; the soft
      // edge comes from the sun's shadow radius instead.
      renderer.shadowMap.type = THREE.PCFShadowMap;
      host.appendChild(renderer.domElement);
      mark("renderer");

      const world = new THREE.Scene();
      // For audits: the scene graph, readable from a test page.
      (window as unknown as { __CITY_SCENE__?: THREE.Scene }).__CITY_SCENE__ = world;
      // `?fog=<density>` overrides the haze, for the audit.
      const fogParam = Number(new URLSearchParams(window.location.search).get("fog"));
      world.fog = createFog(Number.isFinite(fogParam) && fogParam > 0 ? fogParam : undefined);
      /**
       * A background behind the sky dome, as insurance.
       *
       * The dome is a 9 km sphere drawn with `depthTest` off, so if it ever fails
       * to cover the frame — a camera outside it, a clipping problem, a lost
       * context — the result is opaque black, which reads as "the renderer is
       * broken" rather than "the sky is missing". Clearing to the horizon colour
       * makes that failure mode indistinguishable from a slightly flat sky.
       */
      world.background = new THREE.Color(SKY_FOG);

      const sky = createSky();
      world.add(sky.dome);

      /**
       * A bisect switch for the audit: `?hide=ground,sky,lamps,cars,trees`.
       *
       * A region of the frame that renders black while every buffer reports a
       * sane size, every vertex a plausible coordinate and every instance a
       * plausible transform, is being drawn by *something*. Rather than reason
       * about which, this removes candidates one at a time so a single run
       * identifies the culprit. It stays in the product because a renderer that
       * cannot be taken apart is a renderer that cannot be debugged.
       */
      const hidden = new Set(
        (new URLSearchParams(window.location.search).get("hide") ?? "")
          .split(",")
          .map((value) => value.trim())
          .filter(Boolean),
      );

      const lighting = createLighting();
      if (cheap) lighting.sun.shadow.mapSize.set(1024, 1024);
      world.add(lighting.sun, lighting.sun.target, lighting.hemisphere, lighting.fill);
      mark("lights");

      // The environment bake is the single biggest contributor to a render
      // looking lit rather than composited — and, on a software rasteriser, the
      // single most expensive thing in the frame.
      if (cheap) {
        world.environmentIntensity = 0.75;
      } else {
        const environment = bakeSkyEnvironment(renderer, sky.material);
        world.environment = environment;
        world.environmentIntensity = 0.75;
      }
      mark("environment");

      // Count the lamps first: an `InstancedMesh`'s capacity is fixed at
      // construction, and under-sizing it does not draw fewer lamps, it makes the
      // GPU read past the end of the instance buffer.
      let lampTotal = 0;
      for (const rig of scene.signals) lampTotal += rig.lamps.length;
      const materials: MaterialCatalogue = createMaterials(scene.textures, lampTotal);
      mark(`materials (${materials.textures.length} textures)`);
      const handles: CityHandles = buildCityScene(scene, materials, { lod: true });
      world.add(handles.group);
      // Trees grown one by one from their own seeds, in place of the prototypes.
      const forest = hidden.has("trees") ? null : installUniqueTrees(handles, scene);
      if (forest) world.add(forest.group);
      // Real blades on the lawns the camera is near.
      const lawns = handles.statics.filter((m) => m.name === "parcel.green");
      const grassBase = materials.get("parcel.green") as THREE.MeshStandardMaterial;
      const shells = new URLSearchParams(window.location.search).get("shells") !== "0" ? new GrassShells(lawns, grassBase) : null;
      if (hidden.has("ground")) mark("hiding the ground plane");
      else {
        const ground = createGround(extent);
        world.add(ground);
        shells?.carpet(ground.position.y + 0.002, world);
      }
      if (hidden.has("sky")) {
        mark("hiding the sky dome");
        sky.dome.visible = false;
      }
      mark("geometry");

      // Rust already appended the traffic snapshot to the same per-design
      // part lists as the parked vehicles. Drawing traffic.agents separately
      // would put a second car over every vehicle in the road.
      const agentCount = scene.traffic.agents.length;
      setSignalLenses(handles, scene);
      const lampsByAspect = handles.lamps;
      if (!hidden.has("lamps")) world.add(...lampsByAspect);

      // --- camera -------------------------------------------------------------
      const camera = new THREE.PerspectiveCamera(
        chosen.fov,
        initial.width / initial.height,
        // A far view has nothing within tens of metres, and the depth buffer's
        // resolution at 400 m is what makes coplanar ground plates flicker.
        chosen.position[1] > 100 ? 6 : 1.0,
        12000,
      );
      camera.position.set(...chosen.position);
      const lookAt = new THREE.Vector3(...chosen.target);
      camera.lookAt(lookAt);
      sky.follow(camera);
      lighting.focus(lookAt, chosen.radius);

      // This camera is fixed. Select one representation per vehicle once,
      // using the same distance rules as the streamed terrain viewer.
      const lod = new CityLod(handles);
      lod.update(camera.position, camera.getWorldDirection(new THREE.Vector3()), null, chosen.radius);
      if (hidden.has("cars") || hidden.has("trees")) {
        handles.group.traverse((object) => {
          if ((hidden.has("cars") && object.name.startsWith("car/"))
            || (hidden.has("trees") && object.name.startsWith("tree/"))) object.visible = false;
        });
      }

      // The post chain (GTAO + bloom + ACES output) is where geometry stops
      // reading as floating cardboard. It is the most expensive part of the
      // frame after the environment bake, so the cheap audit path skips it.
      const post = cheap
        ? null
        : createPost(renderer, world, {
            camera,
            foliageMask: foliageMaskTexture(scene.textures),
          });
      mark(post ? "post" : "post skipped (cheap)");

      // --- loop ---------------------------------------------------------------
      const started = performance.now();
      let frame = 0;
      /**
       * The frame number at the last resize.
       *
       * Readiness cannot simply be "three frames have been drawn": the container
       * is laid out after this effect runs, so the first frames are composed at a
       * fallback size and the canvas is resized afterwards. Reporting ready then
       * lets the audit screenshot a frame that predates the resize, and the
       * result looks like a scene that renders into a third of the frame.
       * Requiring two clean frames *after* the last resize is what makes the
       * screenshot match the window.
       */
      let sizedAt = 0;

      const tick = () => {
        if (disposed) return;
        const elapsed = (performance.now() - started) / 1000;
        sky.update(elapsed);
        forest?.update(camera.position, 40);
        shells?.update(camera.position);
        frame += 1;
        if (post) post.render();
        else renderer.render(world, camera);
        // The audit needs to know a frame has actually been composed, not that
        // the scene graph was populated. Under software WebGL those are seconds
        // apart, and reporting the second one produced blank screenshots.
        if (frame >= 3 && frame > sizedAt + 1 && !window.__CITY_READY__ && (!forest || forest.pending === 0)) {
          mark("first frames");
          window.__CITY_DIAGNOSTICS__ = {
            preset,
            cheap,
            draws: renderer.info.render.calls,
            triangles: renderer.info.render.triangles,
            textures: renderer.info.memory.textures,
            geometries: renderer.info.memory.geometries,
            programs: renderer.info.programs?.length ?? 0,
            missingMaterials: [...materials.missing],
            // A short UV buffer renders its whole group untextured. Naming the
            // material is the difference between "a wall looks wrong somewhere"
            // and a one-line fix in the scene layer.
            uvMismatch: [...materials.uvMismatch],
            forest: forest ? { ...forest.stats, trees: forest.treeCount } : null,
            vehicles: agentCount,
            signals: scene.signals.length,
            lamps: lampsByAspect.map((mesh) => mesh.count),
            litLamps: lampsByAspect.map((mesh) => mesh.userData.litCount),
            exposure: renderer.toneMappingExposure,
            sun: SUN_DIR.toArray(),
            /**
             * Canvas geometry, so a screenshot that is not full-bleed can be
             * diagnosed rather than guessed at. A view that renders a third of
             * the frame and leaves the rest blank looks like a scene problem and
             * is a layout one.
             */
            canvas: {
              bufferWidth: renderer.domElement.width,
              bufferHeight: renderer.domElement.height,
              cssWidth: renderer.domElement.clientWidth,
              cssHeight: renderer.domElement.clientHeight,
              rect: (() => {
                const box = renderer.domElement.getBoundingClientRect();
                return [box.x, box.y, box.width, box.height].map((v) => Math.round(v));
              })(),
              drawingBuffer: [gl.drawingBufferWidth, gl.drawingBufferHeight],
              viewport: (() => {
                const v = new THREE.Vector4();
                renderer.getViewport(v);
                return [v.x, v.y, v.z, v.w];
              })(),
              setSize: renderer.getSize(new THREE.Vector2()).toArray(),
              hostWidth: host.clientWidth,
              hostHeight: host.clientHeight,
              windowWidth: window.innerWidth,
              windowHeight: window.innerHeight,
              pixelRatio: renderer.getPixelRatio(),
              devicePixelRatio: window.devicePixelRatio,
            },
          };
          window.__CITY_READY__ = true;
          document.documentElement.dataset.cityReady = "true";
          onReady?.(window.__CITY_DIAGNOSTICS__);
          // `?once=1`: stop drawing once a finished frame exists, for audits on a
          // software rasteriser that would otherwise keep redrawing while the
          // screenshot waits for its clock.
          if (new URLSearchParams(window.location.search).get("once") === "1") return;
        }
        window.requestAnimationFrame(tick);
      };
      window.requestAnimationFrame(tick);

      const onResize = () => {
        const size = viewportSize();
        renderer.setSize(size.width, size.height);
        camera.aspect = size.width / size.height;
        camera.updateProjectionMatrix();
        post?.setSize(size.width, size.height);
        /**
         * Draw immediately at the new size.
         *
         * Resizing a WebGL canvas discards its drawing buffer. Until the next
         * animation frame the canvas holds whatever the compositor last had, and
         * under SwiftShader a screenshot taken in that window captures a frame
         * composed at the *previous* size — which is how a 1000 px viewport came
         * back with the right-hand 57% blank white. Rendering synchronously here
         * closes the window.
         */
        sizedAt = frame;
        if (post) post.render();
        else renderer.render(world, camera);
      };
      window.addEventListener("resize", onResize);
      /**
       * A `ResizeObserver`, not just the window `resize` event.
       *
       * The canvas is sized from its container, and the container is laid out by
       * React *after* this effect runs — so reading `clientWidth` once at mount
       * gets zero and falls through to a hard-coded 1280x800 that does not match
       * the window. That produced a screenshot with the right-hand third of the
       * frame empty and no error anywhere. The observer also fires on first
       * layout, which is the case that matters.
       */
      const observer = new ResizeObserver(onResize);
      observer.observe(host);

      teardown = () => {
        observer.disconnect();
        window.removeEventListener("resize", onResize);
        post?.dispose();
        forest?.dispose();
        shells?.dispose();
        handles.dispose();
        materials.dispose();
        sky.dispose();
        lighting.dispose();
        renderer.dispose();
        renderer.domElement.remove();
      };
    } catch (thrown) {
      setError(thrown instanceof Error ? thrown.message : String(thrown));
    }

    return () => {
      disposed = true;
      teardown?.();
    };
  }, [scene, preset, onReady]);

  if (error) {
    return (
      <div style={{ color: "#ff6b6b", font: "13px ui-monospace, monospace", padding: 24 }}>
        city viewer failed: {error}
      </div>
    );
  }
  return <div ref={mount} style={{ width: "100%", height: "100%" }} />;
}

/** Decode helper re-exported so the harness can read a scene without the viewer. */
export { decodeFloats };
