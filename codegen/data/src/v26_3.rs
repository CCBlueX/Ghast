//! Minecraft 26.3 (protocol 777) inputs.
//!
//! Generated like 26.2 ([`crate::v26_2`], whose machinery this reuses): ids, names, state
//! layout and every movement fact come from the 26.3 jar through the committed oracle dumps
//! (`tests/golden/26.3/`); display fields (display names, blast resistance, light, transparency)
//! come from minecraft-data `pc/26.1` by registry name, and the blocks, items and entities that
//! are not in 26.1 take them from the 26.2 tables plus the 26.3 tables below.
//!
//! Sources of the 26.3 tables: display names are `block.minecraft.<name>`,
//! `item.minecraft.<name>` and `entity.minecraft.<name>` of the 26.3 client jar's `en_us`
//! language file. Every block's analogue (and strength override) was checked against the 26.3
//! jar's own `Block.getExplosionResistance()`, `defaultDestroyTime()`, default-state light
//! emission, light dampening and `canOcclude()` (a local dump, not committed): all 90 equal.
//! Destroy times are also checked at generation time against the committed item dump
//! (`v26_2::synthesise`).

use crate::v26_2::{NewBlock, Spec, nb, nbs};

/// Oracle dumps of the 26.3 jar.
pub const ORACLE_VOXELS: &str = "tests/golden/26.3/voxel_shapes.jsonl.gz";

/// 26.3: the 26.2 tables plus the 26.3 ones.
pub const SPEC: Spec = Spec {
    label: "26.3",
    module: "v26_3",
    voxels: ORACLE_VOXELS,
    source: "codegen/data/src/v26_3.rs",
    new_blocks: &[crate::v26_2::NEW_BLOCKS, NEW_BLOCKS],
    new_items: &[crate::v26_2::NEW_ITEMS, NEW_ITEMS],
    new_entities: &[crate::v26_2::NEW_ENTITIES, NEW_ENTITIES],
};

/// Blocks new in 26.3, in registry order.
///
/// - The poplar wood set is registered like the cherry set (`Properties` of the cherry
///   counterpart: planks / logs / wood `strength(2)` or `(2, 3)`, signs, shelf, buttons,
///   pressure plate, trapdoor, door, fence, gate, slab, stairs, sapling, potted sapling); the
///   three coloured poplar leaves are `UntintedParticleLeavesBlock`s like cherry leaves.
/// - Wool stairs and slabs are `registerStair` / `registerSlab` of the wool blocks
///   (`strength(0.8)`): stairs share sandstone stairs' fields (also 0.8), slabs take a sandstone
///   slab's with the wool strength.
/// - Concrete stairs and slabs likewise of the concrete blocks (`strength(1.8)`).
/// - The straw bed (`StrawBedBlock`, not a `BedBlock`) has the bed property set
///   (`strength(0.2)`, `noOcclusion`); the red shrub is a `BushBlock` like the bush; the shelf
///   mushroom (`ShelfMushroomBlock`) has the bush's display fields (instabreak, no occlusion,
///   no light).
pub const NEW_BLOCKS: &[NewBlock] = &[
    nb("poplar_planks", "Poplar Planks", "cherry_planks"),
    nb("poplar_sapling", "Poplar Sapling", "cherry_sapling"),
    nb("poplar_log", "Poplar Log", "cherry_log"),
    nb(
        "stripped_poplar_log",
        "Stripped Poplar Log",
        "stripped_cherry_log",
    ),
    nb("poplar_wood", "Poplar Wood", "cherry_wood"),
    nb(
        "stripped_poplar_wood",
        "Stripped Poplar Wood",
        "stripped_cherry_wood",
    ),
    nb("red_poplar_leaves", "Red Poplar Leaves", "cherry_leaves"),
    nb(
        "orange_poplar_leaves",
        "Orange Poplar Leaves",
        "cherry_leaves",
    ),
    nb(
        "yellow_poplar_leaves",
        "Yellow Poplar Leaves",
        "cherry_leaves",
    ),
    nb("straw_bed", "Straw Bed", "white_bed"),
    nb("red_shrub", "Red Shrub", "bush"),
    nb("white_wool_stairs", "White Wool Stairs", "sandstone_stairs"),
    nb(
        "orange_wool_stairs",
        "Orange Wool Stairs",
        "sandstone_stairs",
    ),
    nb(
        "magenta_wool_stairs",
        "Magenta Wool Stairs",
        "sandstone_stairs",
    ),
    nb(
        "light_blue_wool_stairs",
        "Light Blue Wool Stairs",
        "sandstone_stairs",
    ),
    nb(
        "yellow_wool_stairs",
        "Yellow Wool Stairs",
        "sandstone_stairs",
    ),
    nb("lime_wool_stairs", "Lime Wool Stairs", "sandstone_stairs"),
    nb("pink_wool_stairs", "Pink Wool Stairs", "sandstone_stairs"),
    nb("gray_wool_stairs", "Gray Wool Stairs", "sandstone_stairs"),
    nb(
        "light_gray_wool_stairs",
        "Light Gray Wool Stairs",
        "sandstone_stairs",
    ),
    nb("cyan_wool_stairs", "Cyan Wool Stairs", "sandstone_stairs"),
    nb(
        "purple_wool_stairs",
        "Purple Wool Stairs",
        "sandstone_stairs",
    ),
    nb("blue_wool_stairs", "Blue Wool Stairs", "sandstone_stairs"),
    nb("brown_wool_stairs", "Brown Wool Stairs", "sandstone_stairs"),
    nb("green_wool_stairs", "Green Wool Stairs", "sandstone_stairs"),
    nb("red_wool_stairs", "Red Wool Stairs", "sandstone_stairs"),
    nb("black_wool_stairs", "Black Wool Stairs", "sandstone_stairs"),
    nbs(
        "white_wool_slab",
        "White Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "orange_wool_slab",
        "Orange Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "magenta_wool_slab",
        "Magenta Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "light_blue_wool_slab",
        "Light Blue Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "yellow_wool_slab",
        "Yellow Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "lime_wool_slab",
        "Lime Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "pink_wool_slab",
        "Pink Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "gray_wool_slab",
        "Gray Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "light_gray_wool_slab",
        "Light Gray Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "cyan_wool_slab",
        "Cyan Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "purple_wool_slab",
        "Purple Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "blue_wool_slab",
        "Blue Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "brown_wool_slab",
        "Brown Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs(
        "green_wool_slab",
        "Green Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nbs("red_wool_slab", "Red Wool Slab", "sandstone_slab", 0.8, 0.8),
    nbs(
        "black_wool_slab",
        "Black Wool Slab",
        "sandstone_slab",
        0.8,
        0.8,
    ),
    nb("poplar_shelf", "Poplar Shelf", "cherry_shelf"),
    nb("poplar_sign", "Poplar Sign", "cherry_sign"),
    nb("poplar_wall_sign", "Poplar Wall Sign", "cherry_wall_sign"),
    nb(
        "poplar_hanging_sign",
        "Poplar Hanging Sign",
        "cherry_hanging_sign",
    ),
    nb(
        "poplar_wall_hanging_sign",
        "Poplar Wall Hanging Sign",
        "cherry_wall_hanging_sign",
    ),
    nb(
        "poplar_pressure_plate",
        "Poplar Pressure Plate",
        "cherry_pressure_plate",
    ),
    nb("poplar_trapdoor", "Poplar Trapdoor", "cherry_trapdoor"),
    nb("shelf_mushroom", "Shelf Mushroom", "bush"),
    nb(
        "potted_poplar_sapling",
        "Potted Poplar Sapling",
        "potted_cherry_sapling",
    ),
    nb("poplar_button", "Poplar Button", "cherry_button"),
    nb("poplar_stairs", "Poplar Stairs", "cherry_stairs"),
    nb("poplar_slab", "Poplar Slab", "cherry_slab"),
    nb(
        "poplar_fence_gate",
        "Poplar Fence Gate",
        "cherry_fence_gate",
    ),
    nb("poplar_fence", "Poplar Fence", "cherry_fence"),
    nb("poplar_door", "Poplar Door", "cherry_door"),
    nbs(
        "white_concrete_stairs",
        "White Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "orange_concrete_stairs",
        "Orange Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "magenta_concrete_stairs",
        "Magenta Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "light_blue_concrete_stairs",
        "Light Blue Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "yellow_concrete_stairs",
        "Yellow Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "lime_concrete_stairs",
        "Lime Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "pink_concrete_stairs",
        "Pink Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "gray_concrete_stairs",
        "Gray Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "light_gray_concrete_stairs",
        "Light Gray Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "cyan_concrete_stairs",
        "Cyan Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "purple_concrete_stairs",
        "Purple Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "blue_concrete_stairs",
        "Blue Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "brown_concrete_stairs",
        "Brown Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "green_concrete_stairs",
        "Green Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "red_concrete_stairs",
        "Red Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "black_concrete_stairs",
        "Black Concrete Stairs",
        "sandstone_stairs",
        1.8,
        1.8,
    ),
    nbs(
        "white_concrete_slab",
        "White Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "orange_concrete_slab",
        "Orange Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "magenta_concrete_slab",
        "Magenta Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "light_blue_concrete_slab",
        "Light Blue Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "yellow_concrete_slab",
        "Yellow Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "lime_concrete_slab",
        "Lime Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "pink_concrete_slab",
        "Pink Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "gray_concrete_slab",
        "Gray Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "light_gray_concrete_slab",
        "Light Gray Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "cyan_concrete_slab",
        "Cyan Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "purple_concrete_slab",
        "Purple Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "blue_concrete_slab",
        "Blue Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "brown_concrete_slab",
        "Brown Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "green_concrete_slab",
        "Green Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "red_concrete_slab",
        "Red Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
    nbs(
        "black_concrete_slab",
        "Black Concrete Slab",
        "sandstone_slab",
        1.8,
        1.8,
    ),
];

/// Display names of the non-block items new in 26.3 (`item.minecraft.<name>`): the poplar
/// boats, the sixteen cushions and the sixteen explorer maps.
pub const NEW_ITEMS: &[(&str, &str)] = &[
    ("poplar_boat", "Poplar Boat"),
    ("poplar_chest_boat", "Poplar Boat with Chest"),
    ("white_cushion", "White Cushion"),
    ("orange_cushion", "Orange Cushion"),
    ("magenta_cushion", "Magenta Cushion"),
    ("light_blue_cushion", "Light Blue Cushion"),
    ("yellow_cushion", "Yellow Cushion"),
    ("lime_cushion", "Lime Cushion"),
    ("pink_cushion", "Pink Cushion"),
    ("gray_cushion", "Gray Cushion"),
    ("light_gray_cushion", "Light Gray Cushion"),
    ("cyan_cushion", "Cyan Cushion"),
    ("purple_cushion", "Purple Cushion"),
    ("blue_cushion", "Blue Cushion"),
    ("brown_cushion", "Brown Cushion"),
    ("green_cushion", "Green Cushion"),
    ("red_cushion", "Red Cushion"),
    ("black_cushion", "Black Cushion"),
    ("ocean_monument_map", "Ocean Monument Map"),
    ("woodland_mansion_map", "Woodland Mansion Map"),
    ("buried_trial_chambers_map", "Buried Trial Chambers Map"),
    ("jungle_pyramid_map", "Jungle Pyramid Map"),
    ("swamp_hut_map", "Swamp Hut Map"),
    ("desert_village_map", "Desert Village Map"),
    ("plains_village_map", "Plains Village Map"),
    ("savanna_village_map", "Savanna Village Map"),
    ("snowy_village_map", "Snowy Village Map"),
    ("taiga_village_map", "Taiga Village Map"),
    ("buried_treasure_map", "Buried Treasure Map"),
    ("buried_ancient_city_map", "Buried Ancient City Map"),
    ("buried_mineshaft_map", "Buried Mineshaft Map"),
    ("desert_pyramid_map", "Desert Pyramid Map"),
    ("abandoned_camp_map", "Abandoned Camp Map"),
    ("warm_ocean_ruins_map", "Warm Ocean Ruins Map"),
];

/// Entities new in 26.3: `(name, display name, minecraft-data type, category)`. All three are
/// `MobCategory.MISC` in `EntityTypes`; the boats are filed like the other boats, the cushion
/// (`world.entity.decoration.Cushion`) like the other decoration entities (item frame,
/// painting, leash knot).
pub const NEW_ENTITIES: &[(&str, &str, &str, &str)] = &[
    ("cushion", "Cushion", "other", "Immobile"),
    ("poplar_boat", "Poplar Boat", "other", "Vehicles"),
    (
        "poplar_chest_boat",
        "Poplar Boat with Chest",
        "other",
        "Vehicles",
    ),
];
