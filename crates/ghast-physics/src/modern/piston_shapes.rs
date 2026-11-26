//! Generated from the oracle dump `tests/golden/26.1/piston_shapes.jsonl.gz` (`MC=26.1
//! oracle/run.sh piston-shapes`; 26.2 dumps the same): the collision shapes of a piston's own
//! moving parts as `PistonMovingBlockEntity.getCollisionShape` builds them (re-simplified
//! unions). Do not edit.

use super::rules::shared::{VoxelClass, VoxelShapeRef};

/// Indexed `[facing][kind: 0 extending head, 1 retracting base, 2 sticky base][progress 0, 0.5, 1]`.
#[rustfmt::skip]
pub(super) static SOURCE_SHAPES: [[[VoxelShapeRef; 3]; 3]; 6] = [
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 2, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[1.0, 1.25, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x75c7], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x7012e001c0], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 5, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x1d24b8007], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 6, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffff0000ff, 0xff0000ffffffff00, 0xffffff1818ffffff, 0xffffffff1818ff, 0xff0000ffffffff00, 0xffffff0000ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 6, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffff0000ff, 0xff0000ffffffff00, 0xffffff1818ffffff, 0xffffffff1818ff, 0xff0000ffffffff00, 0xffffff0000ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 6, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffff0000ff, 0xff0000ffffffff00, 0xffffff1818ffffff, 0xffffffff1818ff, 0xff0000ffffffff00, 0xffffff0000ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 6, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xffffffff0000ff, 0xff0000ffffffff00, 0xffffff1818ffffff, 0xffffffff1818ff, 0xff0000ffffffff00, 0xffffff0000ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 2, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[-1.0, -0.25, 0.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x38eb8], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 5, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xff00000000ff0000, 0x180000ff00000000, 0xff18180000ff18, 0xff000000, 0xff00000000ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [8, 5, 8], xs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], ys: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], zs: &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0], cells: &[0xff00000000, 0x18ff00000000ff00, 0x18181818ff181818, 0xff00000000ff, 0xff00000000ff0000], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 6, 3], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x381ffe97ff81ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 2], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[1.0, 1.25, 2.0], cells: &[0x15755], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], cells: &[0x42109c21084], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], cells: &[0x10843f08421], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x39e79e7fe79e79], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 2], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-1.0, -0.25, 0.0], cells: &[0x2abaa], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x42108721084], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 5], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], cells: &[0x108421f84210], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], cells: &[0x279e79ff9e79e7], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], cells: &[0x279e79ff9e79e7], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], cells: &[0x279e79ff9e79e7], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [3, 3, 6], xs: &[0.0, 0.375, 0.625, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], cells: &[0x279e79ff9e79e7], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [2, 3, 3], xs: &[1.0, 1.25, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x21ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [5, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x10087fc0000], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [5, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x100804021ff], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3ffffff84021ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3ffffff84021ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[-1.0, -0.75, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3ffffff84021ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3ffffff84021ff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
    [
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [2, 3, 3], xs: &[-1.0, -0.25, 0.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [5, 3, 3], xs: &[-0.5, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x7fc2010], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [5, 3, 3], xs: &[-0.25, 0.0, 0.25, 0.5, 0.75, 1.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x1ff080402010], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
        [
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.75, 2.0], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Array, sizes: [6, 3, 3], xs: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5], ys: &[0.0, 0.375, 0.625, 1.0], zs: &[0.0, 0.375, 0.625, 1.0], cells: &[0x3fe10087ffffff], empty: false, boxes: &[] },
            VoxelShapeRef { class: VoxelClass::Simple, sizes: [1, 1, 1], xs: &[0.0, 1.0], ys: &[0.0, 1.0], zs: &[0.0, 1.0], cells: &[0x1], empty: false, boxes: &[] },
        ],
    ],
];
