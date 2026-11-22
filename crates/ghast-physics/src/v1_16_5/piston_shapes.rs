//! Generated from the oracle dump `tests/golden/1.16.5/piston_shapes.jsonl.gz` (`MC=1.16.5
//! oracle/run.sh piston-shapes`): the collision shapes of a piston's own moving parts as
//! `PistonBlockEntity.getCollisionShape` builds them (re-simplified unions). Do not edit.

/// One shape: simple (power-of-two grid) or explicit points, sizes, points, filled cells.
pub(super) struct SourceShape {
    pub simple: bool,
    pub sizes: [usize; 3],
    pub xs: &'static [f64],
    pub ys: &'static [f64],
    pub zs: &'static [f64],
    pub cells: &'static [u64],
}

/// Indexed `[facing][kind: 0 extending head, 1 retracting base, 2 sticky base][progress 0, 0.5, 1]`.
#[rustfmt::skip]
pub(super) static SOURCE_SHAPES: [[[SourceShape; 3]; 3]; 6] = [
    [
        [
            SourceShape { simple: false, sizes: [3, 2, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[1.0, 1.25, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x75c7] },
            SourceShape { simple: false, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x7012e001c0] },
            SourceShape { simple: false, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x1d24b8007] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe07ffa5ffe07] },
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe07ffa5ffe07] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe07ffa5ffe07] },
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe07ffa5ffe07] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
    [
        [
            SourceShape { simple: false, sizes: [3, 2, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-1.0, -0.25, 0.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x38eb8] },
            SourceShape { simple: false, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x7000e901c0] },
            SourceShape { simple: false, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x1c003a497000] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff] },
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff] },
            SourceShape { simple: false, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
    [
        [
            SourceShape { simple: false, sizes: [3, 3, 2], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[1.0, 1.25, 2.0], cells: &[0x15755] },
            SourceShape { simple: false, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], cells: &[0x42109c21084] },
            SourceShape { simple: false, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], cells: &[0x10843f08421] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79] },
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79] },
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
    [
        [
            SourceShape { simple: false, sizes: [3, 3, 2], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.25, 0.0], cells: &[0x2abaa] },
            SourceShape { simple: false, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x42108721084] },
            SourceShape { simple: false, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x108421f84210] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], cells: &[0x279e79ff9e79e7] },
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], cells: &[0x279e79ff9e79e7] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], cells: &[0x279e79ff9e79e7] },
            SourceShape { simple: false, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], cells: &[0x279e79ff9e79e7] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
    [
        [
            SourceShape { simple: false, sizes: [2, 3, 3], xs: &[1.0, 1.25, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x21ff] },
            SourceShape { simple: false, sizes: [5, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x10087fc0000] },
            SourceShape { simple: false, sizes: [5, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x100804021ff] },
        ],
        [
            SourceShape { simple: false, sizes: [6, 8, 8], xs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffffffffffff, 0x1818000000, 0x1818000000, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff] },
            SourceShape { simple: false, sizes: [6, 8, 8], xs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffffffffffff, 0x1818000000, 0x1818000000, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [6, 8, 8], xs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffffffffffff, 0x1818000000, 0x1818000000, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff] },
            SourceShape { simple: false, sizes: [6, 8, 8], xs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffffffffffff, 0x1818000000, 0x1818000000, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
    [
        [
            SourceShape { simple: false, sizes: [2, 3, 3], xs: &[-1.0, -0.25, 0.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10] },
            SourceShape { simple: false, sizes: [5, 8, 8], xs: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0x1818000000, 0x1818000000, 0xffffffffffffffff, 0x0, 0x0] },
            SourceShape { simple: false, sizes: [5, 8, 8], xs: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0x1818000000, 0x1818000000, 0x1818000000, 0x1818000000, 0xffffffffffffffff] },
        ],
        [
            SourceShape { simple: false, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff] },
            SourceShape { simple: false, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
        [
            SourceShape { simple: false, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff] },
            SourceShape { simple: false, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff] },
            SourceShape { simple: true, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1] },
        ],
    ],
];
