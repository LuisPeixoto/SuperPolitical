// Draws every place of the world in two ways and measures both while the camera travels.
import { invoke } from "@tauri-apps/api/core";
import { type CustomLayerInterface, Map as MapView, type StyleSpecification, setWorkerUrl } from "maplibre-gl";
import worker from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";
import "maplibre-gl/dist/maplibre-gl.css";

type Way = "circles" | "one draw";

setWorkerUrl(new URL(worker, location.href).href);

document.body.style.cssText = "margin:0;background:#0C1B19";
const box = document.getElementById("map")!;
box.style.cssText = "position:fixed;inset:0";

const style: StyleSpecification = {
  version: 8,
  sources: {},
  layers: [{ id: "sea", type: "background", paint: { "background-color": "#0C1B19" } }],
};

/** The camera goes from the planet to a city and crosses it: longitude, latitude and zoom at the start and at the end of each part. */
const tour = [
  { name: "planet", from: [-60, 10, 1.6], to: [100, 30, 1.6] },
  { name: "continent to state", from: [-50, -15, 3], to: [-42.5, -22, 7] },
  { name: "cities", from: [2, 48.8, 8.5], to: [13, 52, 8.5] },
] as const;
const PART = 4_000;

const nextFrame = () => new Promise<number>((resolve) => requestAnimationFrame(resolve));
const at = (values: number[], share: number) =>
  values[Math.min(values.length - 1, Math.floor(values.length * share))] ?? 0;

function travel(map: MapView, part: (typeof tour)[number], progress: number) {
  const [x, y, zoom] = part.from.map((start, axis) => start + (part.to[axis]! - start) * progress) as [
    number,
    number,
    number,
  ];
  map.jumpTo({ center: [x, y], zoom });
}

/** Every place in one draw call, straight from the numbers the engine would send. */
function oneDraw(places: Float32Array): CustomLayerInterface {
  const count = places.length / 3;
  let program: WebGLProgram;
  let buffer: WebGLBuffer;
  const compile = (gl: WebGL2RenderingContext, type: number, source: string) => {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
    return shader;
  };
  return {
    id: "places",
    type: "custom",
    onAdd(_map, context) {
      const gl = context as WebGL2RenderingContext;
      const points = new Float32Array(places.length);
      for (let i = 0; i < count; i++) {
        const latitude = (places[i * 3 + 1]! * Math.PI) / 180;
        points[i * 3] = places[i * 3]! / 360 + 0.5;
        points[i * 3 + 1] = 0.5 - Math.log(Math.tan(Math.PI / 4 + latitude / 2)) / (2 * Math.PI);
        points[i * 3 + 2] = places[i * 3 + 2]!;
      }
      program = gl.createProgram()!;
      gl.attachShader(
        program,
        compile(
          gl,
          gl.VERTEX_SHADER,
          `#version 300 es
          in vec3 place; uniform mat4 matrix; uniform float size;
          void main() { gl_Position = matrix * vec4(place.xy, 0.0, 1.0); gl_PointSize = size * clamp(log(place.z + 1.0) / 6.0, 0.5, 3.0); }`,
        ),
      );
      gl.attachShader(
        program,
        compile(
          gl,
          gl.FRAGMENT_SHADER,
          `#version 300 es
          precision mediump float; out vec4 color;
          void main() { float edge = length(gl_PointCoord - 0.5); if (edge > 0.5) discard; color = vec4(0.89, 0.71, 0.36, 1.0) * 0.8; }`,
        ),
      );
      gl.linkProgram(program);
      buffer = gl.createBuffer()!;
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, points, gl.STATIC_DRAW);
    },
    render(context, options) {
      const gl = context as WebGL2RenderingContext;
      gl.useProgram(program);
      gl.uniformMatrix4fv(
        gl.getUniformLocation(program, "matrix"),
        false,
        options.defaultProjectionData.mainMatrix as unknown as Float32Array,
      );
      gl.uniform1f(gl.getUniformLocation(program, "size"), 2.5 * devicePixelRatio);
      const place = gl.getAttribLocation(program, "place");
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.enableVertexAttribArray(place);
      gl.vertexAttribPointer(place, 3, gl.FLOAT, false, 0, 0);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.drawArrays(gl.POINTS, 0, count);
    },
  };
}

/** How much of the picture has the color of the places, to know that they were really drawn. */
function goldShare(gl: WebGL2RenderingContext): number {
  const { drawingBufferWidth: width, drawingBufferHeight: height } = gl;
  const pixels = new Uint8Array(width * height * 4);
  gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  let gold = 0;
  for (let i = 0; i < pixels.length; i += 4) if (pixels[i]! > pixels[i + 2]! + 40) gold++;
  return (100 * gold) / (width * height);
}

async function measure(way: Way, places: Float32Array, borders: GeoJSON.FeatureCollection): Promise<string[]> {
  const begin = performance.now();
  const map = new MapView({
    container: box,
    style,
    center: [0, 20],
    zoom: 1.6,
    attributionControl: false,
    fadeDuration: 0,
  });
  const problems: string[] = [];
  map.on("error", (event) => problems.push(event.error.message));
  await new Promise((resolve) => map.once("load", resolve));
  map.addSource("borders", { type: "geojson", data: borders });
  map.addLayer({ id: "land", type: "fill", source: "borders", paint: { "fill-color": "#1C3B36" } });
  map.addLayer({ id: "lines", type: "line", source: "borders", paint: { "line-color": "#4F7F76", "line-width": 1 } });
  if (way === "circles") {
    const features: GeoJSON.Feature[] = [];
    for (let i = 0; i < places.length; i += 3) {
      features.push({
        type: "Feature",
        properties: { people: places[i + 2] },
        geometry: { type: "Point", coordinates: [places[i]!, places[i + 1]!] },
      });
    }
    map.addSource("places", { type: "geojson", data: { type: "FeatureCollection", features } });
    map.addLayer({
      id: "places",
      type: "circle",
      source: "places",
      paint: {
        "circle-color": "#E3B55B",
        "circle-radius": ["interpolate", ["linear"], ["get", "people"], 0, 1, 1_000_000, 5],
      },
    });
  } else {
    map.addLayer(oneDraw(places));
  }
  await new Promise((resolve) => map.once("idle", resolve));
  const lines = [`${way}: ready in ${Math.round(performance.now() - begin)} ms`];

  for (const part of tour) {
    const gaps: number[] = [];
    const start = await nextFrame();
    let last = start;
    while (last - start < PART) {
      travel(map, part, (last - start) / PART);
      const now = await nextFrame();
      gaps.push(now - last);
      last = now;
    }
    // Without waiting for the screen: the time to draw one frame and to have the pixels.
    const gl = map.getCanvas().getContext("webgl2")!;
    const pixel = new Uint8Array(4);
    const costs: number[] = [];
    for (let i = 0; i < 30; i++) {
      travel(map, part, 0.9 + i / 300);
      const before = performance.now();
      map.redraw();
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
      costs.push(performance.now() - before);
    }
    const drawn = goldShare(gl);
    gaps.sort((a, b) => a - b);
    costs.sort((a, b) => a - b);
    const rate = (1000 * gaps.length) / gaps.reduce((sum, gap) => sum + gap, 0);
    lines.push(
      `  ${part.name.padEnd(20)} ${rate.toFixed(1).padStart(6)} frames/s, 95% under ${at(gaps, 0.95).toFixed(1)} ms, ` +
        `worst ${at(gaps, 1).toFixed(1)} ms, one frame costs ${at(costs, 0.5).toFixed(1)} ms, places on ${drawn.toFixed(1)}% of the picture`,
    );
  }
  map.remove();
  return [...lines, ...problems];
}

function screen(): string {
  const gl = document.createElement("canvas").getContext("webgl2");
  const details = gl?.getExtension("WEBGL_debug_renderer_info");
  const card = gl && details ? String(gl.getParameter(details.UNMASKED_RENDERER_WEBGL)) : "unknown";
  return `${innerWidth} × ${innerHeight}, ${devicePixelRatio} pixels per point, ${card}\n${navigator.userAgent}`;
}

let report = "";
let passed = true;
try {
  const places = new Float32Array(await (await fetch("/places.bin")).arrayBuffer());
  const borders = (await (await fetch("/borders.json")).json()) as GeoJSON.FeatureCollection;
  report = `${screen()}\n${places.length / 3} places, ${borders.features.length} outlines\n`;
  for (const way of ["circles", "one draw"] as const) report += `${(await measure(way, places, borders)).join("\n")}\n`;
} catch (error) {
  passed = false;
  report += `It failed: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}\n`;
}
if (await invoke<boolean>("self_check_wanted")) await invoke("finish_self_check", { passed, report });
else console.log(report);
