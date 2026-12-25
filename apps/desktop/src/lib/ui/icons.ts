const files = import.meta.glob<string>("../../../../../design/icons/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

/** The 31 icons of the design, by the name of their file. */
export const icons: Readonly<Record<string, string>> = Object.fromEntries(
  Object.entries(files).map(([path, svg]) => [path.split("/").pop()!.replace(".svg", ""), svg.trim()]),
);
export const iconNames = Object.keys(icons).sort();
