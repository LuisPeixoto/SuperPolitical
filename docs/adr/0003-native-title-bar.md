# 0003. The window keeps the title bar of each system

**Status:** accepted, phase 1.

## Situation

The reference starts at the header of the game and shows no window controls. A custom title bar would look closer to it, but moving, snapping,
double click, full screen and accessibility behave differently on Windows, macOS and each Linux desktop.

## Decision

The three systems keep their own title bar, in the dark theme, with the background of the game. The area below it is the reference.

## Cost

About 30 px less of height than a borderless window. The full-screen mode, which hides the bar, comes with the player's settings in phase 3.
