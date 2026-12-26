import { invoke, isTauri } from "@tauri-apps/api/core";

/** The few things the interface asks of the shell. In a plain browser (development and tests) the settings live in the page. */
export interface Backend {
  loadSettings(): Promise<string | null>;
  saveSettings(text: string): Promise<void>;
  /** How many years the self check lives in observer mode, or 0 when nobody asked for a check. */
  selfCheckWanted(): Promise<number>;
  finishSelfCheck(passed: boolean, report: string): Promise<void>;
  /** Other words for what an adviser said, from a model of this computer. Nothing keeps the ones of the game. */
  rewrite(asked: Rewriting): Promise<string | null>;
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
  selfCheckWanted: () => invoke<number>("self_check_wanted"),
  finishSelfCheck: (passed, report) => invoke("finish_self_check", { passed, report }),
  rewrite: (asked) => invoke<string | null>("rewrite", { ...asked }),
};

const KEY = "superpolitical.settings";
const page: Backend = {
  loadSettings: async () => localStorage.getItem(KEY),
  saveSettings: async (text) => localStorage.setItem(KEY, text),
  selfCheckWanted: async () => 0,
  finishSelfCheck: async () => {},
  rewrite: async () => null,
};

/** A frame opened by the self check has no shell of its own, so it behaves like a page. */
export const backend: Backend = isTauri() && window.top === window ? shell : page;
