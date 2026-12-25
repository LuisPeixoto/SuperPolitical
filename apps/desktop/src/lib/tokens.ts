// Written by tools/tokens.mjs from design/tokens.json. Do not edit by hand.
export type ColorName = "bg" | "panel" | "raised" | "sea" | "line" | "line-strong" | "off" | "ink" | "body" | "muted" | "outline" | "you" | "positive" | "warning" | "critical" | "party-1" | "party-2" | "party-3" | "undecided";
export type TextRole = "rail" | "caption" | "detail" | "base" | "row" | "lead" | "control-large" | "card-title-small" | "card-title" | "panel-title" | "figure" | "title-side" | "title" | "display-small" | "display" | "display-large";
export type ScaleName = "approval" | "risk" | "damage" | "governing-parties";
export type PaletteName = "standard" | "safe" | "contrast";

export const colorNames: readonly ColorName[] = ["bg","panel","raised","sea","line","line-strong","off","ink","body","muted","outline","you","positive","warning","critical","party-1","party-2","party-3","undecided"];
export const textRoles: readonly TextRole[] = ["rail","caption","detail","base","row","lead","control-large","card-title-small","card-title","panel-title","figure","title-side","title","display-small","display","display-large"];
export const scaleSteps: Readonly<Record<ScaleName, number>> = {"approval":5,"risk":5,"damage":5,"governing-parties":4};
/** The four colours that stand for a palette in Settings: the player, good, attention and a rival. */
export const palettePreviews: Readonly<Record<PaletteName, readonly string[]>> = {"standard":["#FF7A4D","#7FB0A1","#E3C27A","#8FB4DB"],"safe":["#F2C230","#5FB0FF","#F1ECE2","#A8B8C8"],"contrast":["#FFB000","#6FE3C1","#FFF0A8","#A9C4FF"]};
/** Colours of people, used only by the portrait editor. */
export const portraitColors = {"skin":["#EBC3A6","#DDAA86","#C68F69","#A97150","#7F5036","#5B3827"],"hair":["#17130F","#3B2517","#6E4B2D","#A5814E","#6E2F18","#5F5E5C"],"clothes":["#16302B","#2C4C74","#6B2F46","#3E3A5A","#7A6330","#22262B"]} as const;
export const motion = {"fast":120,"base":160,"slow":200} as const;
