// The faces drawn for the design. In phase 3 a generator takes this place, behind the same function.
const files = import.meta.glob<string>("../../../../../design/portraits/*.jpg", {
  query: "?url",
  import: "default",
  eager: true,
});
const byName = new Map(Object.entries(files).map(([path, url]) => [path.split("/").pop()!.replace(".jpg", ""), url]));

export const people = [...byName.keys()].filter((name) => !/-(face|large)$/.test(name)).sort();

/** The smallest file that is still sharp at this size, or nothing when the person has no picture. */
export function portraits(person: string, shape: "face" | "photo", size: number): string | undefined {
  const [face, full, large] = [byName.get(`${person}-face`), byName.get(person), byName.get(`${person}-large`)];
  if (shape === "face" && size <= 80) return face ?? full;
  return size > 300 ? (large ?? full) : (full ?? face);
}
