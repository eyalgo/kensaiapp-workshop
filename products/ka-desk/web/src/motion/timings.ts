/** DESIGN.md § Components, *Motion*, with § Elevation & Depth, *Pointer turn*. */

export const WATER = { travelPx: 46, durationMs: 9_000 } as const;

/** Each cloud takes the next period, so no two near each other drift together. */
export const CLOUD = {
  travelPx: 90,
  periodsMs: [38_000, 60_000, 47_000, 53_000],
  // The share of its own period each next cloud starts ahead by.
  phaseStep: 0.37,
} as const;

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

/** The `id` of a rise, by which an entrance finds the ones inside its panels. */
export const RISE_ID = "change-line-rise";
