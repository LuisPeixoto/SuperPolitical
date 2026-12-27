<script lang="ts" module>
  import { setWorkerUrl, type Map as Camera } from "maplibre-gl";
  import worker from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";

  setWorkerUrl(new URL(worker, location.href).href);

  /** The maps on screen that are already drawn. The self check moves their camera to count frames. */
  export const drawn = new Set<Camera>();

  /** Where the last map was looking. The next one begins there and flies, so that going from the planet to a city is one movement. */
  let last: { center: [number, number]; zoom: number } | undefined;

  /** The map of the last screen, whole and out of the page. The next screen takes it and has nothing to load. */
  interface Rested {
    view: Camera;
    holder: HTMLElement;
    dots: PlacesLayer;
    places: Places;
    shapes: Shapes;
    /** The colours it was drawn with. Another palette needs another map. */
    palette: string | undefined;
  }
  let rested: Rested | undefined;
</script>

<script lang="ts">
  import type { FeatureCollection } from "geojson";
  import relief from "$design/map/relief.jpg";
  import {
    Map as MapView,
    type GeoJSONSource,
    type ImageSource,
    type MapMouseEvent,
    type StyleSpecification,
  } from "maplibre-gl";
  import "maplibre-gl/dist/maplibre-gl.css";
  import { untrack } from "svelte";
  import { ask, askNumbers } from "../engine/client.ts";
  import type { LayerName, PlaceId } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Pin from "../ui/Pin.svelte";
  import type { Tone } from "../ui/types.ts";
  import { areaTones, limits, scaleOf, step, steps } from "./layers.ts";
  import { nearest, PlacesLayer, type Places } from "./places.ts";
  import { outlineOf, type Shapes } from "./shapes.ts";
  import { bandTones, topographic, type ViewName } from "./terrain.ts";

  /** Something that is happening somewhere, over the map. */
  export interface Mark {
    key: string | number;
    longitude: number;
    latitude: number;
    icon: string;
    tone: Tone;
    label: string;
    onopen?: () => void;
  }

  /** From one point to another, in hundred-thousandths of a degree. `weight` goes from 0 to 1. */
  export interface Arc {
    from: readonly [number, number];
    to: readonly [number, number];
    tone: Tone;
    weight: number;
    label: string;
  }

  interface Props {
    label: string;
    /** What the colours say. Without a layer, each country has a colour different from its neighbours. */
    layer?: LayerName | null;
    /** How the land looks. A layer, or a colour for each country, goes over any of them. */
    view?: ViewName;
    /** In the layer of areas, the only kinds that are painted. */
    kinds?: readonly number[];
    /** The country that the others are seen from, in the layers of trust and trade. */
    about?: number | null;
    selected?: PlaceId | null;
    /** The country of the player, in the colour of the player. */
    mine?: number | null;
    /** Where the map starts. A change flies there. */
    focus?: PlaceId | null;
    /** The part of the window covered by panels, so the focus stays in sight. */
    padding?: { top?: number; right?: number; bottom?: number; left?: number };
    marks?: readonly Mark[];
    /** A colour for some countries, such as how each one votes. The others stay in the dark. */
    tones?: ReadonlyMap<number, Tone>;
    /** The same for regions, such as who holds each one. They go over the colours of the countries. */
    held?: ReadonlyMap<number, Tone>;
    /** A map that is only a picture: it does not move and has no names. */
    still?: boolean;
    past?: boolean;
    /** Shows only this country, with the rest of the world in the dark. */
    only?: number | null;
    /** What to write over each region, such as its value. */
    values?: ReadonlyMap<number, string>;
    /** Lines between two points, such as who sells to whom. */
    arcs?: readonly Arc[];
    onpick?: (place: PlaceId) => void;
    /** The limits between the steps of the layer, for the legend. */
    onlimits?: (limits: number[]) => void;
  }
  let {
    label,
    layer = null,
    view: look = "political",
    kinds,
    about = null,
    selected = null,
    mine = null,
    focus = null,
    padding = {},
    marks = [],
    tones,
    held,
    still = false,
    past = false,
    only = null,
    values,
    arcs = [],
    onpick,
    onlimits,
  }: Props = $props();

  type Level = "country" | "region";
  const REGIONS_FROM = 3.4;
  const TOWNS_FROM = 6.2;
  // The map draws its own letters and takes the weight from the name of the family (app.css).
  const font = ["Schibsted Grotesk Bold"];

  let box: HTMLDivElement;
  let map = $state.raw<MapView>();
  let shapes = $state.raw<Shapes>();
  let places: Places | undefined;
  let dots: PlacesLayer | undefined;
  let level = $state<Level>("country");
  let shown = $state.raw<({ x: number; y: number } | undefined)[]>([]);

  const color = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim();
  const empty: FeatureCollection = { type: "FeatureCollection", features: [] };
  const tints = ["party-3", "party-2", "positive", "warning", "party-1", "critical", "scale-damage-1", "off"] as const;

  function style(): StyleSpecification {
    const label = (id: string, filter: unknown[], minzoom: number, maxzoom: number, size: unknown, tone: string) => ({
      id,
      type: "symbol",
      source: "labels",
      filter,
      minzoom,
      maxzoom,
      layout: {
        "text-field": ["get", "text"],
        "text-font": font,
        "text-size": size,
        "text-letter-spacing": 0.04,
        "text-max-width": 9,
        "symbol-sort-key": ["get", "order"],
        "text-padding": 4,
      },
      paint: { "text-color": color(tone), "text-halo-color": color("outline"), "text-halo-width": 1.4 },
    });
    const kind = (name: string) => ["==", ["get", "kind"], name];
    const room = (least: number, most: number) => [
      "all",
      kind("country"),
      [">=", ["get", "room"], least],
      ["<", ["get", "room"], most],
    ];
    return {
      version: 8,
      sources: {
        relief: {
          type: "image",
          url: new URL(relief, location.href).href,
          // The drawing goes from 169° W to 191° E; scripts/relief.mjs says where it ends.
          coordinates: [
            [-169, 83],
            [191, 83],
            [191, -59.8407],
            [-169, -59.8407],
          ],
        },
        land: { type: "geojson", data: empty, tolerance: 0.3 },
        borders: { type: "geojson", data: empty, tolerance: 0.3 },
        chosen: { type: "geojson", data: empty },
        labels: { type: "geojson", data: empty },
        towns: { type: "geojson", data: empty },
        arcs: { type: "geojson", data: empty },
        ends: { type: "geojson", data: empty },
      },
      layers: [
        { id: "sea", type: "background", paint: { "background-color": color("sea") } },
        {
          id: "relief",
          type: "raster",
          source: "relief",
          paint: {
            "raster-fade-duration": 0,
            // The drawing is made for the planet. From close it would be only a stain.
            "raster-opacity": ["interpolate", ["linear"], ["zoom"], 5, 1, 7.5, 0.12],
          },
        },
        {
          id: "land",
          type: "fill",
          source: "land",
          paint: {
            "fill-color": ["to-color", ["coalesce", ["feature-state", "color"], color("off")]],
            // From close, the colour says less and the places say more.
            "fill-opacity": [
              "interpolate",
              ["linear"],
              ["zoom"],
              5,
              ["coalesce", ["feature-state", "alpha"], 0],
              8,
              ["*", 0.5, ["coalesce", ["feature-state", "alpha"], 0]],
            ],
            "fill-antialias": false,
          },
        },
        {
          id: "region-borders",
          type: "line",
          source: "borders",
          filter: ["==", ["get", "kind"], 2],
          minzoom: 2.6,
          paint: {
            "line-color": color("outline"),
            "line-width": ["interpolate", ["linear"], ["zoom"], 3, 0.4, 7, 1.2],
            "line-opacity": ["interpolate", ["linear"], ["zoom"], 2.6, 0, 3.6, 0.6],
          },
        },
        {
          id: "coast",
          type: "line",
          source: "borders",
          filter: ["==", ["get", "kind"], 0],
          paint: { "line-color": color("positive"), "line-width": 0.6, "line-opacity": 0.35 },
        },
        {
          id: "country-borders",
          type: "line",
          source: "borders",
          filter: ["==", ["get", "kind"], 1],
          paint: {
            "line-color": color("outline"),
            "line-width": ["interpolate", ["linear"], ["zoom"], 1, 0.7, 5, 1.8, 9, 3],
            "line-opacity": 0.9,
          },
        },
        {
          id: "chosen",
          type: "line",
          source: "chosen",
          layout: { "line-join": "round" },
          paint: { "line-color": color("ink"), "line-width": ["interpolate", ["linear"], ["zoom"], 1, 1.4, 6, 2.6] },
        },
        {
          id: "arcs",
          type: "line",
          source: "arcs",
          layout: { "line-cap": "round", "line-join": "round" },
          paint: {
            "line-color": ["get", "color"],
            "line-width": ["+", 1, ["*", 7, ["get", "weight"]]],
            "line-opacity": 0.72,
          },
        },
        ...(still
          ? []
          : [
              label(
                "countries-large",
                room(150_000, 1e12),
                0,
                6,
                ["interpolate", ["linear"], ["zoom"], 1, 11, 4, 17],
                "ink",
              ),
              label(
                "countries-middle",
                room(15_000, 150_000),
                1.7,
                7,
                ["interpolate", ["linear"], ["zoom"], 2, 10.5, 5, 16],
                "ink",
              ),
              label(
                "countries-small",
                room(0, 15_000),
                3.2,
                8,
                ["interpolate", ["linear"], ["zoom"], 3, 10.5, 6, 15],
                "ink",
              ),
              label("values", kind("value"), 0, 24, ["interpolate", ["linear"], ["zoom"], 2, 11, 5, 16], "ink"),
              label("region-codes", ["all", kind("region"), ["!=", ["get", "code"], ""]], 3.6, 5.2, 12, "ink"),
              label("regions", kind("region"), 5.2, 8.2, ["interpolate", ["linear"], ["zoom"], 5, 12, 8, 17], "ink"),
              {
                id: "ends",
                type: "symbol",
                source: "ends",
                layout: {
                  "text-field": ["get", "text"],
                  "text-font": font,
                  "text-size": 13,
                  "text-offset": [0, -0.9],
                  "symbol-sort-key": ["get", "order"],
                  "text-allow-overlap": false,
                },
                paint: { "text-color": color("ink"), "text-halo-color": color("outline"), "text-halo-width": 1.6 },
              },
              {
                id: "towns",
                type: "symbol",
                source: "towns",
                layout: {
                  "text-field": ["get", "text"],
                  "text-font": font,
                  "text-size": ["interpolate", ["linear"], ["get", "size"], 4, 11.5, 7, 15],
                  "text-anchor": "left",
                  "text-offset": [0.6, 0],
                  "text-max-width": 12,
                  "symbol-sort-key": ["-", ["get", "size"]],
                  "text-padding": 3,
                },
                paint: {
                  "text-color": color("body"),
                  "text-halo-color": color("outline"),
                  "text-halo-width": 1.4,
                },
              },
            ]),
      ] as StyleSpecification["layers"],
    };
  }

  /** The planet from side to side. */
  const planet = () => ({ center: [11, 24] as [number, number], zoom: Math.log2(box.clientWidth / 512) });

  $effect(() => {
    const palette = document.documentElement.dataset.palette;
    const found = !still && rested?.palette === palette ? rested : undefined;
    if (found) rested = undefined;
    const holder = found?.holder ?? Object.assign(document.createElement("div"), { className: "holder" });
    box.append(holder);
    if (found) {
      found.view.resize();
      const leave = hear(found.view);
      [places, dots, shapes, map] = [found.places, found.dots, found.shapes, found.view];
      level = found.view.getZoom() >= REGIONS_FROM ? "region" : "country";
      void writeTowns(found.view);
      drawn.add(found.view);
      box.dataset.ready = "true";
      return () => rest(found.view, leave);
    }
    const view = new MapView({
      container: holder,
      style: style(),
      ...(still || !last ? planet() : last),
      minZoom: Math.min(1, Math.log2(box.clientWidth / 512)),
      maxZoom: 13,
      maxPitch: 0,
      dragRotate: false,
      pitchWithRotate: false,
      attributionControl: false,
      fadeDuration: 0,
      interactive: !still,
      locale: { "Map.Title": untrack(() => label) },
    });
    view.touchZoomRotate.disableRotation();
    view.keyboard.disableRotation();
    let gone = false;
    const leave = hear(view);
    view.once("load", async () => {
      const [outlines, points] = await Promise.all([game.shapes(), game.places()]);
      if (gone) return;
      (view.getSource("land") as GeoJSONSource).setData(outlines.regions);
      (view.getSource("borders") as GeoJSONSource).setData(outlines.borders);
      places = points;
      dots = new PlacesLayer(points);
      view.addLayer(dots, still ? undefined : "countries-large");
      shapes = outlines;
      map = view;
      if (!still) void writeTowns(view);
      drawn.add(view);
      box.dataset.ready = "true";
    });
    return () => {
      gone = true;
      rest(view, leave);
    };

    /** The map goes out of the page. When it is whole, it waits for the next screen. */
    function rest(view: MapView, leave: () => void) {
      leave();
      drawn.delete(view);
      const whole = map === view && !still && dots && places && shapes;
      map = undefined;
      holder.remove();
      if (!whole) return view.remove();
      rested?.view.remove();
      rested = { view, holder, dots: dots!, places: places!, shapes: untrack(() => shapes!), palette };
    }
  });

  /** What this screen wants to know about the map. The answer stops all of it. */
  function hear(view: MapView): () => void {
    const zoomed = () => (level = view.getZoom() >= REGIONS_FROM ? "region" : "country");
    const moved = () => {
      if (still) return;
      const { lng, lat } = view.getCenter();
      last = { center: [lng, lat], zoom: view.getZoom() };
      void writeTowns(view);
    };
    const clicked = (event: MapMouseEvent) => pick(view, event.point, event.lngLat);
    const over = () => (view.getCanvas().style.cursor = onpick ? "pointer" : "");
    const out = () => (view.getCanvas().style.cursor = "");
    const all = [
      view.on("zoom", zoomed),
      view.on("render", place),
      view.on("moveend", moved),
      view.on("click", clicked),
      view.on("mousemove", "land", over),
      view.on("mouseleave", "land", out),
    ];
    return () => {
      for (const one of all) one.unsubscribe();
      out();
    };
  }

  function place() {
    const view = map;
    if (!view || (marks.length === 0 && shown.length === 0)) return;
    // A pin that would cover another one waits until the map is closer. The first ones matter more.
    const placed: { x: number; y: number }[] = [];
    shown = marks.map((mark) => {
      const { x, y } = view.project([mark.longitude, mark.latitude]);
      if (placed.some((other) => Math.hypot(other.x - x, other.y - y) < 46)) return undefined;
      placed.push({ x, y });
      return { x, y };
    });
  }
  $effect(() => {
    void marks;
    untrack(place);
  });

  function pick(view: MapView, point: { x: number; y: number }, at: { lng: number; lat: number }) {
    if (!onpick || !places) return;
    const zoom = view.getZoom();
    if (zoom >= TOWNS_FROM) {
      // Within 24 pixels of the pointer.
      const reach = (24 * 360) / (512 * 2 ** zoom);
      const found = nearest(places, ((at.lng + 540) % 360) - 180, at.lat, reach, zoom);
      if (found !== undefined) return onpick({ kind: "town", id: places.town[found]! });
    }
    const region = view.queryRenderedFeatures([point.x, point.y], { layers: ["land"] })[0]?.id;
    if (typeof region !== "number") return;
    onpick(zoom >= REGIONS_FROM ? { kind: "region", id: region } : { kind: "country", id: game.countryOf(region) });
  }

  /** The names of the largest towns in sight. The engine knows them all; only these cross. */
  async function writeTowns(view: MapView) {
    if (values || arcs.length) return;
    const zoom = view.getZoom();
    const source = view.getSource("towns") as GeoJSONSource | undefined;
    if (!source) return;
    if (zoom < 3.2) return void source.setData(empty);
    const bounds = view.getBounds();
    const turn = (degrees: number) => Math.round((((degrees + 540) % 360) - 180) * 1e5);
    const wide = bounds.getEast() - bounds.getWest() >= 360;
    const towns = await ask("names", {
      west: wide ? -180e5 : turn(bounds.getWest()),
      east: wide ? 180e5 : turn(bounds.getEast()),
      south: Math.round(bounds.getSouth() * 1e5),
      north: Math.round(bounds.getNorth() * 1e5),
      limit: zoom < 5 ? 40 : 90,
    });
    source.setData({
      type: "FeatureCollection",
      features: towns.map(([text, longitude, latitude, people]) => ({
        type: "Feature",
        properties: { text, size: Math.log10(people + 1) },
        geometry: { type: "Point", coordinates: [longitude / 1e5, latitude / 1e5] },
      })),
    });
  }

  // Names of countries and regions, in the language of the player.
  $effect(() => {
    const info = game.info;
    if (!map || !info || still) return;
    const at = (x: number, y: number) => ({ type: "Point" as const, coordinates: [x / 1e5, y / 1e5] });
    (map.getSource("labels") as GeoJSONSource).setData({
      type: "FeatureCollection",
      features: [
        ...(values || arcs.length ? [] : info.countries).map((country) => ({
          type: "Feature" as const,
          properties: {
            kind: "country",
            text: game.name(country).toLocaleUpperCase(i18n.language),
            room: country.room,
            order: -country.room,
          },
          geometry: at(...country.label),
        })),
        ...info.regions
          .map((region, id) => [region, id] as const)
          .filter(([[, , , , room], id]) => room > 0 && (values ? values.has(id) : !arcs.length))
          .map(([[name, , x, y, room, code], id]) => ({
            type: "Feature" as const,
            properties: values
              ? { kind: "value", text: `${code || name} ${values.get(id)}`, room, order: -room }
              : { kind: "region", text: name, code, room, order: -room },
            geometry: at(x, y),
          })),
      ],
    });
    map.setLayoutProperty("region-codes", "text-field", ["get", "code"]);
  });

  // Lines from place to place, bent so that the ones of the same way do not hide each other.
  $effect(() => {
    if (!map) return;
    const point = ([x, y]: readonly [number, number]) => [x / 1e5, y / 1e5] as const;
    const bent = ({ from, to }: Arc) => {
      const [[x, y], [far, high]] = [point(from), point(to)];
      const reach = Math.hypot(far - x, high - y) * 0.18;
      return Array.from({ length: 33 }, (_, i) => {
        const [t, u] = [i / 32, 1 - i / 32];
        const middle = [(x + far) / 2, Math.min(80, (y + high) / 2 + reach)] as const;
        return [u * u * x + 2 * u * t * middle[0] + t * t * far, u * u * y + 2 * u * t * middle[1] + t * t * high];
      });
    };
    (map.getSource("arcs") as GeoJSONSource).setData({
      type: "FeatureCollection",
      features: arcs.map((arc) => ({
        type: "Feature",
        properties: { color: color(arc.tone), weight: arc.weight },
        geometry: { type: "LineString", coordinates: bent(arc) },
      })),
    });
    (map.getSource("ends") as GeoJSONSource).setData({
      type: "FeatureCollection",
      features: arcs
        .filter((arc) => arc.label)
        .map((arc, order) => ({
          type: "Feature",
          properties: { text: arc.label, order },
          geometry: { type: "Point", coordinates: [...point(arc.to)] },
        })),
    });
  });

  // The colours of the territories.
  $effect(() => {
    const [view, info, outlines, name, from] = [map, game.info, shapes, layer, about];
    const [chosen, taken, moved] = [tones, held, world.controls];
    const bare = look !== "political" && !name && !chosen && !taken && only === null;
    void [game.month, i18n.language, past, only, arcs.length, kinds?.length];
    if (!view || !info || !outlines) return;
    const now = only === null ? level : "region";
    let old = false;
    void (async () => {
      const paint = (region: number, tone: string, alpha: number) =>
        view.setFeatureState({ source: "land", id: region }, { color: color(tone), alpha });
      dots?.paint(
        ["warning", ...[1, 2, 3, 4, 5].map((at) => `scale-approval-${at}`)].map((tone, at) =>
          rgb(color(tone), at ? 1 : 0.8),
        ),
      );
      if (bare) {
        for (const { id } of outlines.regions.features) paint(id as number, "off", 0);
        if (look !== "satellite") {
          dots?.color(undefined, false);
          return onlimits?.([]);
        }
        // From the sky at night, a city shines by how many people it has and by what they can pay.
        const light = rgb(color("warning"), 1);
        dots?.paint([0.3, 0.16, 0.28, 0.45, 0.65, 0.9].map((alpha) => [...light.slice(0, 3), alpha]));
        const wealth = new Float32Array(
          await askNumbers("layer", { layer: "economy", level: "town", past, about: null }),
        );
        if (old || !map) return;
        dots?.color(steps(wealth, limits(wealth)), false, true);
        return onlimits?.([]);
      }
      if (!name) {
        for (const { id } of outlines.regions.features) {
          // A region that changed hands has the colour of who governs it now. A new country has one of its own.
          const [home, by] = [info.regions[id as number]![1], moved.get(id as number)];
          const owner = by ?? home;
          const country = info.countries[owner]!;
          const own = owner === mine;
          const hidden = only !== null && info.regions[id as number]![1] !== only;
          const special = taken?.get(id as number) ?? (chosen && !own ? (chosen.get(owner) ?? "off") : undefined);
          if (special) {
            paint(id as number, special, hidden ? 0.08 : special === "off" ? 0.3 : 0.62);
            continue;
          }
          paint(
            id as number,
            own ? "you" : by === null ? "undecided" : tints[country.color]!,
            hidden ? 0.08 : own ? 0.75 : arcs.length ? 0.22 : 0.5,
          );
        }
        dots?.color(undefined);
        return onlimits?.([]);
      }
      if (name === "areas") {
        // The number is already the kind, so there are no steps to work out.
        const [regions, towns] = (
          await Promise.all([
            askNumbers("layer", { layer: name, level: "region", past, about: null }),
            askNumbers("layer", { layer: name, level: "town", past, about: null }),
          ])
        ).map((buffer) => new Float32Array(buffer));
        if (old || !map) return;
        const kept = (kind: number) => (kind > 0 && (!kinds || kinds.includes(kind)) ? kind : 0);
        dots?.paint([rgb(color("off"), 0.35), ...areaTones.map((tone) => rgb(color(tone), 1))]);
        for (const { id } of outlines.regions.features) {
          const kind = kept(regions![id as number]!);
          const hidden = only !== null && info.regions[id as number]![1] !== only;
          paint(id as number, kind ? areaTones[kind - 1]! : "off", hidden ? 0.05 : kind ? 0.3 : 0.15);
        }
        dots?.color(Uint8Array.from(towns!, kept));
        return onlimits?.([]);
      }
      const [numbers, towns] = (
        await Promise.all([
          askNumbers("layer", { layer: name, level: now, past, about: from }),
          askNumbers("layer", { layer: name, level: "town", past, about: from }),
        ])
      ).map((buffer) => new Float32Array(buffer));
      if (old || !map) return;
      // A map of one country is about the differences inside it.
      const range = only === null ? undefined : info.countries[only]?.regions;
      const between = limits(range && now === "region" ? numbers!.slice(...range) : numbers!);
      for (const { id } of outlines.regions.features) {
        const at = step(numbers![now === "country" ? info.regions[id as number]![1] : (id as number)]!, between);
        const hidden = only !== null && info.regions[id as number]![1] !== only;
        paint(id as number, at ? `scale-${scaleOf(name)}-${at}` : "off", hidden ? 0.08 : at ? 0.78 : 0.35);
      }
      // Where each region has its number, the dots of the towns would only hide it.
      dots?.color(only === null ? steps(towns!, between) : undefined, only !== null);
      onlimits?.(between);
    })().catch(() => {
      // The game was closed while the map asked. The next one paints it again.
    });
    return () => (old = true);
  });

  // How the land looks. The palette of the player changes the colours of the height.
  $effect(() => {
    const [view, now] = [map, look];
    if (!view) return;
    void [i18n.language, game.month];
    let old = false;
    const set = (name: "saturation" | "contrast" | "brightness-min" | "brightness-max", value: number) =>
      view.setPaintProperty("relief", `raster-${name}`, value);
    const [saturation, contrast, least, most] = {
      political: [0, 0, 0, 1],
      geographic: [0.35, 0.12, 0.03, 1],
      topographic: [0, 0, 0, 1],
      satellite: [-0.55, 0.1, 0, 0.42],
    }[now] as [number, number, number, number];
    set("saturation", saturation);
    set("contrast", contrast);
    set("brightness-min", least);
    set("brightness-max", most);
    view.setPaintProperty("relief", "raster-opacity", [
      "interpolate",
      ["linear"],
      ["zoom"],
      5,
      1,
      8.5,
      now === "political" ? 0.12 : now === "satellite" ? 0.3 : 0.6,
    ]);
    const address =
      now === "topographic"
        ? topographic(bandTones.map((tone) => rgb(color(tone), 1).map((part) => part * 255)))
        : Promise.resolve(new URL(relief, location.href).href);
    void address.then((url) => {
      if (!old && map && drawnFrom !== url) (view.getSource("relief") as ImageSource).updateImage({ url });
      if (!old) drawnFrom = url;
    });
    return () => (old = true);
  });
  let drawnFrom = new URL(relief, location.href).href;

  // The outline of what is selected.
  $effect(() => {
    const [view, info, outlines, one] = [map, game.info, shapes, selected];
    if (!view || !info || !outlines) return;
    const range: [number, number] | undefined =
      one?.kind === "country"
        ? info.countries[one.id]?.regions
        : one?.kind === "region"
          ? [one.id, one.id + 1]
          : undefined;
    (view.getSource("chosen") as GeoJSONSource).setData(range ? outlineOf(outlines.lines, ...range) : empty);
  });

  // Goes to the place in focus.
  let first = true;
  $effect(() => {
    const [view, one] = [map, focus];
    // Without a place in focus there is nothing to do, unless the map began where another one was.
    if (!view || (!one && !(first && last && !still))) return;
    const target = one ? untrack(() => where(one)) : planet();
    if (!target) return;
    const go = { ...target, padding: { top: 0, right: 0, bottom: 0, left: 0, ...untrack(() => padding) } };
    const calm =
      still ||
      !last ||
      matchMedia("(prefers-reduced-motion: reduce)").matches ||
      document.documentElement.dataset.motion === "reduced";
    if (calm) view.jumpTo(go);
    else view.flyTo({ ...go, duration: 900, essential: true });
    first = false;
  });

  function where({ kind, id }: PlaceId): { center: [number, number]; zoom: number } | undefined {
    const info = game.info;
    if (!info) return undefined;
    const pixels = Math.min(box.clientWidth, box.clientHeight * 1.3);
    const fit = (room: number, x: number, y: number, most: number) => {
      const degrees = Math.max(0.15, Math.sqrt(room / 1000)) * 1.75;
      return {
        center: [x / 1e5, y / 1e5] as [number, number],
        zoom: Math.min(most, Math.log2((360 * pixels) / (512 * degrees))),
      };
    };
    if (kind === "country") {
      const country = info.countries[id];
      return country && fit(country.room, ...country.label, 7);
    }
    if (kind === "region") {
      const region = info.regions[id];
      return region && fit(region[4], region[2], region[3], 8.5);
    }
    if (!places) return undefined;
    // The largest place of the municipality. The columns are in order of municipality and, inside it, of size.
    const at = places.town.indexOf(id);
    if (at < 0) return where({ kind: "region", id: regionOfTown(id) });
    return { center: [places.longitude[at]! / 1e5, places.latitude[at]! / 1e5], zoom: 8.6 };
  }

  function regionOfTown(town: number): number {
    const country = game.info?.countries.find(({ towns: [from, to] }) => town >= from && town < to);
    return country?.regions[0] ?? 0;
  }

  function rgb(text: string, alpha: number): number[] {
    const value = parseInt(text.slice(1), 16);
    return [((value >> 16) & 255) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255, alpha];
  }
</script>

<div class="map" data-measure="skip">
  <div
    class="view"
    bind:this={box}
    data-map
    role={still ? "img" : undefined}
    aria-label={still ? label : undefined}
  ></div>
  {#each marks as mark, at (mark.key)}{#if shown[at]}<Pin
        x={shown[at].x}
        y={shown[at].y}
        icon={mark.icon}
        tone={mark.tone}
        label={mark.label}
        onopen={mark.onopen}
      />{/if}{/each}
</div>

<style>
  .map {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--sea);
  }

  .view {
    position: absolute;
    inset: 0;
    font-family: var(--font);
  }

  .view :global(.holder) {
    width: 100%;
    height: 100%;
  }
</style>
