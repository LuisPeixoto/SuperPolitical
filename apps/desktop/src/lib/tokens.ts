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
/** Colours of the generator of faces. */
export const faceColors = {"skin":[["#EBC3A6","#B97F62","#FBE3D0"],["#DDAA86","#A56C4C","#F3CDAF"],["#C68F69","#8A5638","#E2B492"],["#A97150","#6F432B","#C9936F"],["#7F5036","#4D2C1C","#A57253"],["#5B3827","#321C13","#80543D"],["#E3B98F","#AC7B54","#F6DAB8"]],"hair":[["#17130F","#3B322B"],["#3B2517","#6B4730"],["#6E4B2D","#A67B50"],["#A5814E","#DBBC83"],["#6E2F18","#B05B34"],["#5F5E5C","#A7A6A3"],["#B5B4B0","#ECEBE7"]],"eyes":["#3A2417","#4E6A5A","#5C7E92","#5D7A4B"],"lips":["#A9483F","#A3423F","#8E3A38","#B0463C","#9C4740"],"shirts":["#EDEFEA","#F1ECE2","#DCE4EA","#EFE6DA"],"ties":["#6B2B33","#2F5D52","#24435F","#8C5A2E","#5A3F6E"],"backs":["#3A5A50","#3E5A7A","#5A4A66","#4A5578","#6E5E40"],"you":"#5B4A3E","edge":"#0F211D","blush":["#C4574A","#A8443A"],"dark":["#2A120B","#1A0E09","#2B0F0B","#070504"],"lipShade":"#7A2C22","eyeWhite":"#EDE8E1","earring":"#E9D9AE","glasses":"#1A1512","clothes":["#16302B","#2C4C74","#6B2F46","#3E3A5A","#7A6330","#22262B"],"pin":"#FF7A4D","mouth":["#4A1512","#F4F0EA","#B4544A"]} as const;
/** Colours of a city seen from above. */
export const cityColors = ["#132A25","#29513B","#38564D","#C9B27A","#04100E","#7C8F84","#8FA79A","#B3C7BB","#E3EBDD","#22555F","#4C8E9A"] as const;
/** Colours of the places where a scene happens. */
export const sceneColors = {"sky":["#2A5550","#1B3A38","#0A1719"],"light":["#E3C27A","#FF7A4D","#E8EFE4"],"block":["#10241F","#16302A","#1D3A33"],"floor":["#0F1F1C","#0C1B19","#050D0C"],"wood":["#2B1F17","#3F2E22","#5B4433"],"wall":["#24423C","#1A322E","#12241F"],"metal":["#2B3B3D","#3D5254","#577073"],"cloth":["#6B2F46","#2C4C74","#7A6330"],"paper":["#E8E1D2","#B9AF9B"],"water":["#1E4A52","#2F6B73"],"leaf":["#1F4735","#2F6147"]} as const;
export const motion = {"fast":120,"base":160,"slow":200} as const;
