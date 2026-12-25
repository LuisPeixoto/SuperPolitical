import type { Tone } from "./types.ts";

export interface Toast {
  id: number;
  text: string;
  tone: Extract<Tone, "positive" | "warning" | "critical" | "muted">;
  action?: { label: string; run: () => void };
}

/** Short notices. The ones about a problem stay until they are dismissed; the others leave on their own. */
class Toasts {
  list = $state<Toast[]>([]);
  #next = 1;

  show(text: string, options: Partial<Omit<Toast, "id" | "text">> = {}, seconds = 6): number {
    const toast: Toast = { id: this.#next++, text, tone: "muted", ...options };
    // Three at a time: more than that is noise, and the oldest leaves first.
    this.list = [...this.list, toast].slice(-3);
    if (toast.tone !== "critical") setTimeout(() => this.dismiss(toast.id), seconds * 1000);
    return toast.id;
  }

  dismiss(id: number): void {
    this.list = this.list.filter((toast) => toast.id !== id);
  }
}

export const toasts = new Toasts();
