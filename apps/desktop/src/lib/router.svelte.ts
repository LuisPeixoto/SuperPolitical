/** The address of a screen is what comes after `#`, so any screen can be opened directly, by a link or by a test. */
class Router {
  path = $state(read());

  constructor() {
    if (typeof window !== "undefined") window.addEventListener("hashchange", () => (this.path = read()));
  }

  get parts(): string[] {
    return this.path.split("/").filter(Boolean);
  }

  go(path: string): void {
    location.hash = path;
  }
}

function read(): string {
  return typeof location === "undefined" ? "/" : decodeURI(location.hash.slice(1)) || "/";
}

export const router = new Router();
