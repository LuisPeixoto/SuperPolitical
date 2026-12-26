import type { CustomLayerInterface, Map as MapView } from "maplibre-gl";

/** Every inhabited place of the world, in columns. */
export interface Places {
  count: number;
  longitude: Int32Array;
  latitude: Int32Array;
  people: Uint32Array;
  town: Uint32Array;
}

export function readPlaces(buffer: ArrayBuffer): Places {
  const count = new Uint32Array(buffer, 0, 1)[0]!;
  const at = (column: number) => 4 + column * count * 4;
  return {
    count,
    longitude: new Int32Array(buffer, at(0), count),
    latitude: new Int32Array(buffer, at(1), count),
    people: new Uint32Array(buffer, at(2), count),
    town: new Uint32Array(buffer, at(3), count),
  };
}

/** From which size a place is drawn at each zoom. Without a graphics card, what weighs is how many are drawn. */
const tiers = [
  { people: 1_000_000, zoom: 0 },
  { people: 200_000, zoom: 2.4 },
  { people: 50_000, zoom: 3.8 },
  { people: 10_000, zoom: 5.2 },
  { people: 2_000, zoom: 6.4 },
  { people: 0, zoom: 7.4 },
] as const;
const CELL = 10;
const ACROSS = 360 / CELL;

export interface Cell {
  tier: number;
  column: number;
  row: number;
  first: number;
  count: number;
}

/** Puts the places in groups by size and by area, so only the ones in sight are drawn, each group in one go. */
export function group(places: Places): { order: Uint32Array; cells: Cell[] } {
  const keys = new Uint32Array(places.count);
  for (let i = 0; i < places.count; i++) {
    const tier = tiers.findIndex((one) => places.people[i]! >= one.people);
    const column = Math.min(ACROSS - 1, Math.floor((places.longitude[i]! / 1e5 + 180) / CELL));
    const row = Math.min(180 / CELL - 1, Math.floor((places.latitude[i]! / 1e5 + 90) / CELL));
    keys[i] = (tier * 18 + row) * ACROSS + column;
  }
  const order = Uint32Array.from({ length: places.count }, (_, i) => i).sort((a, b) => keys[a]! - keys[b]!);
  const cells: Cell[] = [];
  for (let i = 0; i < order.length; i++) {
    const key = keys[order[i]!]!;
    const last = cells.at(-1);
    const [column, line] = [key % ACROSS, Math.floor(key / ACROSS)];
    if (last && last.tier === Math.floor(line / 18) && last.row === line % 18 && last.column === column)
      last.count += 1;
    else cells.push({ tier: Math.floor(line / 18), row: line % 18, column, first: i, count: 1 });
  }
  return { order, cells };
}

/** The place nearest to a point of the map, among the ones that are drawn at this zoom. */
export function nearest(
  places: Places,
  longitude: number,
  latitude: number,
  reach: number,
  zoom: number,
): number | undefined {
  const smallest = [...tiers].reverse().find((tier) => zoom >= tier.zoom)?.people ?? 0;
  const [x, y] = [longitude * 1e5, latitude * 1e5];
  const squeeze = Math.cos((latitude * Math.PI) / 180);
  let [best, found]: [number, number | undefined] = [(reach * 1e5) ** 2, undefined];
  for (let i = 0; i < places.count; i++) {
    const north = places.latitude[i]! - y;
    if (north * north > best || places.people[i]! < smallest) continue;
    const east = (places.longitude[i]! - x) * squeeze;
    const distance = north * north + east * east;
    if (distance < best) [best, found] = [distance, i];
  }
  return found;
}

const vertex = `#version 300 es
in vec2 place; in float people; in float step_; uniform mat4 matrix; uniform float size; uniform vec4 colors[6]; out vec4 color;
void main() {
  gl_Position = matrix * vec4(place, 0.0, 1.0);
  gl_PointSize = size * clamp(log(people + 1.0) / 7.5, 0.7, 2.4);
  color = colors[int(step_)];
}`;
const fragment = `#version 300 es
precision mediump float; in vec4 color; out vec4 pixel; uniform float glow;
void main() {
  float edge = length(gl_PointCoord - 0.5);
  if (edge > 0.5) discard;
  if (glow > 0.5) {
    float light = pow(1.0 - edge * 2.0, 2.2);
    pixel = vec4(color.rgb * light * color.a, light * color.a * 0.5);
    return;
  }
  pixel = vec4(color.rgb * (edge > 0.36 ? 0.35 : 1.0), 1.0) * color.a;
}`;

/** Draws the places in one layer of our own (ADR 0009). */
export class PlacesLayer implements CustomLayerInterface {
  readonly id = "places";
  readonly type = "custom" as const;
  #map?: MapView;
  #program?: WebGLProgram;
  #steps?: WebGLBuffer;
  #buffers: WebGLBuffer[] = [];
  #fresh = false;
  #hidden = false;
  #glow = false;
  readonly #order: Uint32Array;
  readonly #cells: Cell[];
  readonly #values: Uint8Array;
  #colors = new Float32Array(24).fill(1);

  constructor(private readonly places: Places) {
    ({ order: this.#order, cells: this.#cells } = group(places));
    this.#values = new Uint8Array(places.count);
  }

  /** The six colours: the plain one and the five steps of a layer. Each one is red, green, blue and opacity, from 0 to 1. */
  paint(colors: readonly (readonly number[])[]): void {
    this.#colors = new Float32Array(colors.flat());
    this.#map?.triggerRepaint();
  }

  /** The step of each municipality in the layer that is on, from 1 to 5, or nothing for the plain colour. `hidden` draws none of them, and `glow` draws lights. */
  color(steps: Uint8Array | undefined, hidden = false, glow = false): void {
    [this.#hidden, this.#glow] = [hidden, glow];
    for (let i = 0; i < this.#order.length; i++) this.#values[i] = steps?.[this.places.town[this.#order[i]!]!] ?? 0;
    this.#fresh = false;
    this.#map?.triggerRepaint();
  }

  onAdd(map: MapView, context: WebGLRenderingContext | WebGL2RenderingContext): void {
    const gl = context as WebGL2RenderingContext;
    this.#map = map;
    const program = gl.createProgram()!;
    for (const [type, source] of [
      [gl.VERTEX_SHADER, vertex],
      [gl.FRAGMENT_SHADER, fragment],
    ] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "places");
    this.#program = program;
    const points = new Float32Array(this.places.count * 3);
    this.#order.forEach((from, to) => {
      const latitude = (this.places.latitude[from]! / 1e5) * (Math.PI / 180);
      points[to * 3] = this.places.longitude[from]! / 360e5 + 0.5;
      points[to * 3 + 1] = 0.5 - Math.log(Math.tan(Math.PI / 4 + latitude / 2)) / (2 * Math.PI);
      points[to * 3 + 2] = this.places.people[from]!;
    });
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, points, gl.STATIC_DRAW);
    this.#steps = gl.createBuffer()!;
    this.#buffers = [buffer, this.#steps];
    this.#fresh = false;
  }

  onRemove(_map: MapView, context: WebGLRenderingContext | WebGL2RenderingContext): void {
    if (this.#program) context.deleteProgram(this.#program);
    for (const buffer of this.#buffers) context.deleteBuffer(buffer);
    this.#map = undefined;
  }

  render(
    context: WebGLRenderingContext | WebGL2RenderingContext,
    options: Parameters<CustomLayerInterface["render"]>[1],
  ): void {
    if (this.#hidden) return;
    const gl = context as WebGL2RenderingContext;
    const map = this.#map;
    if (!map || !this.#program) return;
    const zoom = map.getZoom();
    const program = this.#program;
    gl.useProgram(program);
    const place = (name: string) => gl.getAttribLocation(program, name);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#buffers[0]!);
    gl.enableVertexAttribArray(place("place"));
    gl.vertexAttribPointer(place("place"), 2, gl.FLOAT, false, 12, 0);
    gl.enableVertexAttribArray(place("people"));
    gl.vertexAttribPointer(place("people"), 1, gl.FLOAT, false, 12, 8);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.#steps!);
    if (!this.#fresh) {
      gl.bufferData(gl.ARRAY_BUFFER, this.#values, gl.DYNAMIC_DRAW);
      this.#fresh = true;
    }
    gl.enableVertexAttribArray(place("step_"));
    gl.vertexAttribPointer(place("step_"), 1, gl.UNSIGNED_BYTE, false, 0, 0);
    gl.uniform1f(
      gl.getUniformLocation(program, "size"),
      (2 + Math.max(0, zoom - 2) * 0.55) * (this.#glow ? 2.6 : 1) * devicePixelRatio,
    );
    gl.uniform1f(gl.getUniformLocation(program, "glow"), this.#glow ? 1 : 0);
    gl.uniform4fv(gl.getUniformLocation(program, "colors"), this.#colors);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    const bounds = map.getBounds();
    const [west, east, south, north] = [bounds.getWest(), bounds.getEast(), bounds.getSouth(), bounds.getNorth()];
    const matrix = options.defaultProjectionData.mainMatrix as unknown as Float32Array;
    // The world repeats itself at the sides, so it is drawn once for each turn in sight.
    for (let turn = Math.floor((west + 180) / 360); turn <= Math.floor((east + 180) / 360); turn++) {
      const shifted = Float32Array.from(matrix);
      for (let i = 0; i < 4; i++) shifted[12 + i] = matrix[12 + i]! + matrix[i]! * turn;
      gl.uniformMatrix4fv(gl.getUniformLocation(program, "matrix"), false, shifted);
      let [first, count] = [0, 0];
      const draw = () => count > 0 && gl.drawArrays(gl.POINTS, first, count);
      for (const cell of this.#cells) {
        const left = cell.column * CELL - 180 + turn * 360;
        const bottom = cell.row * CELL - 90;
        if (
          // Lights are small, so towns of a size below are also seen.
          zoom < (this.#glow ? tiers[Math.max(0, cell.tier - 1)]! : tiers[cell.tier]!).zoom ||
          left > east ||
          left + CELL < west ||
          bottom > north ||
          bottom + CELL < south
        )
          continue;
        // Neighbours in the buffer are drawn together.
        if (cell.first === first + count) count += cell.count;
        else {
          draw();
          [first, count] = [cell.first, cell.count];
        }
      }
      draw();
    }
  }
}
