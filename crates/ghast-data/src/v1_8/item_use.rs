//! The 1.8.9 item classes by what their use in the air (`Item.onStartUse`, the right click no
//! block or entity took: the block-place packet with no block) does on the client. Each item's
//! class is the class that declares its `onStartUse` in the real game (oracle facts
//! `{"type":"item","use"}` of `tests/golden/1.8.9/air_use.jsonl.gz`;
//! `tests/oracle_air_use_1_8.rs` checks every item against them, and the food facts too:
//! minecraft-data's 1.8 food list names the melon block and the cake and misses the melon slice,
//! the carrot and the potato).

/// The class that declares an item's `onStartUse` (`Item.onStartUse` for the items without
/// their own).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UseClass {
    /// `Item.onStartUse`: nothing.
    Plain,
    /// `FoodItem`: eaten when the player can eat (`canConsume`).
    Food,
    /// `SwordItem`: blocking.
    Sword,
    /// `BowItem`: drawn with an arrow in the main inventory or in creative.
    Bow,
    /// `ArmorItem`: put on when its armor slot is empty.
    Armor,
    /// `BucketItem`: fills or pours where its own ray hits.
    Bucket,
    /// `MilkBucketItem`: drunk.
    MilkBucket,
    /// `SnowballItem`, `EggItem`, `ExperienceBottleItem`: thrown (one used up outside creative).
    Thrown,
    /// `EnderPearlItem`: thrown outside creative (one used up), nothing in creative.
    EnderPearl,
    /// `PotionItem`: a splash potion is thrown (one used up outside creative), any other drunk.
    Potion,
    /// `BoatItem`: one used up outside creative when a boat fits where its own ray hits.
    Boat,
    /// `GlassBottleItem`: filled where its own ray (still liquids) hits water.
    GlassBottle,
    /// `LilyPadItem`: placed above still water its own ray hits.
    LilyPad,
    /// `FishingRodItem`: casts or reels in; the arm swings.
    FishingRod,
    /// `EnderEyeItem`: nothing on the client (the server throws it).
    EnderEye,
    /// `SpawnEggItem`: nothing on the client.
    SpawnEgg,
    /// `EmptyMapItem`: becomes a filled map with the client world's next map id.
    EmptyMap,
    /// `WritableBookItem`: opens the book screen.
    WritableBook,
    /// `WrittenBookItem`: nothing on the client (the server opens the book).
    WrittenBook,
    /// `CarrotOnAStickItem`: boosts a pig the player rides, else nothing.
    CarrotOnAStick,
}

/// The jar's class names of a use class (several items share some).
#[must_use]
pub fn class_names(c: UseClass) -> &'static [&'static str] {
    match c {
        UseClass::Plain => &["Item"],
        UseClass::Food => &["FoodItem"],
        UseClass::Sword => &["SwordItem"],
        UseClass::Bow => &["BowItem"],
        UseClass::Armor => &["ArmorItem"],
        UseClass::Bucket => &["BucketItem"],
        UseClass::MilkBucket => &["MilkBucketItem"],
        UseClass::Thrown => &["SnowballItem", "EggItem", "ExperienceBottleItem"],
        UseClass::EnderPearl => &["EnderPearlItem"],
        UseClass::Potion => &["PotionItem"],
        UseClass::Boat => &["BoatItem"],
        UseClass::GlassBottle => &["GlassBottleItem"],
        UseClass::LilyPad => &["LilyPadItem"],
        UseClass::FishingRod => &["FishingRodItem"],
        UseClass::EnderEye => &["EnderEyeItem"],
        UseClass::SpawnEgg => &["SpawnEggItem"],
        UseClass::EmptyMap => &["EmptyMapItem"],
        UseClass::WritableBook => &["WritableBookItem"],
        UseClass::WrittenBook => &["WrittenBookItem"],
        UseClass::CarrotOnAStick => &["CarrotOnAStickItem"],
    }
}

/// The class that declares item `item`'s `onStartUse`; `None` for an id the game does not know.
#[must_use]
pub fn use_class(item: u16) -> Option<UseClass> {
    super::Item::from_id(item)?;
    Some(match item {
        _ if is_food(item) => UseClass::Food,
        267 | 268 | 272 | 276 | 283 => UseClass::Sword,
        261 => UseClass::Bow,
        298..=317 => UseClass::Armor,
        325..=327 => UseClass::Bucket,
        335 => UseClass::MilkBucket,
        332 | 344 | 384 => UseClass::Thrown,
        368 => UseClass::EnderPearl,
        373 => UseClass::Potion,
        333 => UseClass::Boat,
        374 => UseClass::GlassBottle,
        111 => UseClass::LilyPad,
        346 => UseClass::FishingRod,
        381 => UseClass::EnderEye,
        383 => UseClass::SpawnEgg,
        395 => UseClass::EmptyMap,
        386 => UseClass::WritableBook,
        387 => UseClass::WrittenBook,
        398 => UseClass::CarrotOnAStick,
        _ => UseClass::Plain,
    })
}

/// The item is a `FoodItem` (the jar's classes).
#[must_use]
#[inline]
pub fn is_food(item: u16) -> bool {
    /// One bit per item id below 512.
    const FOOD: [u64; 8] = [
        0x0,
        0x0,
        0x0,
        0x0,
        0x8000020004000010,
        0x80f92060000005,
        0x18038011780,
        0x0,
    ];
    FOOD.get(usize::from(item / 64))
        .is_some_and(|w| w >> (item % 64) & 1 != 0)
}

/// The hunger points a `FoodItem` restores (`getHungerPoints` of its stack with data 0: the fish
/// items vary with their data, cooked salmon and the raw fish beyond cod are not told apart);
/// `None` for anything else.
#[must_use]
pub fn food_points(item: u16) -> Option<u8> {
    Some(match item {
        260 | 322 | 367 => 4,
        282 | 366 | 396 | 424 => 6,
        297 | 350 | 393 | 412 => 5,
        319 | 363 | 391 | 411 => 3,
        320 | 364 | 400 => 8,
        349 | 357 | 360 | 365 | 375 | 394 | 423 => 2,
        392 => 1,
        413 => 10,
        _ => return None,
    })
}

/// Food eaten at any hunger (`alwaysEdible`: the golden apple).
#[must_use]
pub fn always_edible(item: u16) -> bool {
    item == 322
}

/// `PotionItem.isThrowable`: the splash bit of a potion's data value.
#[must_use]
pub fn is_splash(damage: i16) -> bool {
    damage as u16 & 16384 != 0
}

/// The arrow (what a bow needs in the main inventory outside creative).
pub const ARROW: u16 = 262;
