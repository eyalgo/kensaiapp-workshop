The stage is the tilted 3D surface every board and scene sits on. It rests at `tilt-rest`, draws a grid floor at `space-12`, and turns up to `tilt-reach` toward the pointer.

**You provide:** the lanes and slabs, positioned on the stage. Give each slab a depth token as its `translateZ`.

- The parent sets `perspective: var(--persp-stage)`. The stage itself sets `transform-style: preserve-3d`.
- With no pointer over it, the stage sways slowly so the depth reads at rest. The pointer takes over on entry and hands back on leave.
- A hovered or focused slab rises to `z-3` and counter-rotates by the stage's tilt, so it faces the reader flat.
- Under reduced motion the stage holds `tilt-rest` and does not sway or follow the pointer.
- Do not put running text directly on the floor. Text belongs on slabs.
