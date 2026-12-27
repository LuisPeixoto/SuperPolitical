import { invoke, isTauri } from "@tauri-apps/api/core";

/** The few things the interface asks of the shell. In a plain browser (development and tests) the settings live in the page. */
export interface Backend {
  loadSettings(): Promise<string | null>;
  saveSettings(text: string): Promise<void>;
  /** Puts the window over the whole screen, or back in its frame. */
  fullscreen(on: boolean): Promise<void>;
  /** How many years the self check lives in observer mode, or 0 when nobody asked for a check. */
  selfCheckWanted(): Promise<number>;
  finishSelfCheck(passed: boolean, report: string): Promise<void>;
  /** Other words for what an adviser said, from a model of this computer. Nothing keeps the ones of the game. */
  rewrite(asked: Rewriting): Promise<string | null>;
  /** The window of the system that prints the page, or keeps it in a PDF. */
  print(): Promise<void>;
  /** A file of the soundtrack, or null when this copy came without it. */
  music(file: string): Promise<ArrayBuffer | null>;
}

export interface Rewriting {
  address: string;
  model: string;
  words: string;
  facts: string[];
  language: string;
}

const shell: Backend = {
  loadSettings: () => invoke<string | null>("load_settings"),
  saveSettings: (text) => invoke("save_settings", { text }),
  fullscreen: (on) => invoke("fullscreen", { on }),
  selfCheckWanted: () => invoke<number>("self_check_wanted"),
  finishSelfCheck: (passed, report) => invoke("finish_self_check", { passed, report }),
  rewrite: (asked) => invoke<string | null>("rewrite", { ...asked }),
  print: () => invoke("print"),
  music: async (file) => {
    const bytes = await invoke<ArrayBuffer>("music", { file });
    return bytes.byteLength > 0 ? bytes : null;
  },
};

const KEY = "superpolitical.settings";
const page: Backend = {
  loadSettings: async () => localStorage.getItem(KEY),
  saveSettings: async (text) => localStorage.setItem(KEY, text),
  // A page may only do it after a click, so when it opens the browser says no and nothing is lost.
  fullscreen: async (on) => {
    if (on && !document.fullscreenElement) await document.documentElement.requestFullscreen();
    else if (!on && document.fullscreenElement) await document.exitFullscreen();
  },
  selfCheckWanted: async () => 0,
  finishSelfCheck: async () => {},
  rewrite: async () => null,
  print: async () => window.print(),
  // A page has the files only where a test says that somebody serves them.
  music: async (file) => {
    if (localStorage.getItem("superpolitical.music") !== "served") return null;
    const answer = await fetch(`music/${file}`).catch(() => null);
    return answer?.ok && answer.headers.get("content-type") === "audio/mpeg" ? answer.arrayBuffer() : null;
  },
};

/** A frame opened by the self check has no shell of its own, so it behaves like a page. */
export const backend: Backend = isTauri() && window.top === window ? shell : page;
