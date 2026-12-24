/** DESIGN.md § Components, *Motion*, with § Elevation & Depth, *Pointer turn*. */

export const WATER = { travelPx: 46, durationMs: 9_000 } as const;

/** The sun swells from scale 1 to `scale` and back. */
export const SUN_SWELL = { scale: 1.035, durationMs: 6_000 } as const;

/** The rays make one full turn about the sun's centre. */
export const RAYS_SWEEP = { durationMs: 140_000 } as const;

/** The sun ring makes one full turn about the same centre. */
export const RING_SPIN = { durationMs: 90_000 } as const;

export const BALL_HOP = { heightPx: 36, durationMs: 1_100 } as const;

export const LANTERN_SWING = { degrees: 5, durationMs: 3_400 } as const;

export const TURN = { maxDegrees: 7, perspectivePx: 1_100, durationMs: 300 } as const;

export const ENTRANCE = {
  risePx: 22,
  durationMs: 800,
  easing: "cubic-bezier(0.2, 0.7, 0.2, 1)",
  staggerMs: 60,
  maxDelayMs: 300,
} as const;

export const RISE = { risePx: 8, durationMs: 240 } as const;

/** A stone's one movement: DESIGN's *Live state change* row gives its 240 ms and 8px. */
export const MOVE = { liftPx: 8, durationMs: 240 } as const;

/** The `id` of a rise, by which an entrance finds the ones inside its panels. */
export const RISE_ID = "change-line-rise";
