//! The 1.12.2 item classes by what their use in the air (Legacy Yarn `Item.method_13649`, the
//! right click no block or entity took) does on the client. Each item's class is the class that
//! declares that method in the real game (oracle facts `{"type":"item","use"}` of
//! `air_use.jsonl.gz`; `tests/oracle_air_use_1_12.rs` checks every item against them).

/// The class that declares an item's use in the air (`Item` for the items without their own).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UseClass {
    /// `Item`: passes.
    Plain,
    /// `FoodItem`: eaten when the player can eat (not full, or always edible; never while
    /// invulnerable), else fails.
    Food,
    /// `ArmorItem`: put on when its slot is empty, else fails.
    Armor,
    /// `ElytraItem`: put on when the chest slot is empty, else fails.
    Elytra,
    /// `BoatItem`: a boat where its own ray (any fluid) hits, room permitting.
    Boat,
    /// `BowItem`: drawn with arrows anywhere in the inventory or in creative, else fails.
    Bow,
    /// `BucketItem`: fills (from still fluids) or pours where its own ray hits.
    Bucket,
    /// `MilkBucketItem`: drunk.
    MilkBucket,
    /// `GlassBottleItem`: filled where its own ray (still fluids) hits water.
    GlassBottle,
    /// `LilyPadItem`: placed above still water its own ray hits.
    LilyPad,
    /// `EnderEyeItem`: held (the server throws it) unless its own ray hits an end portal frame.
    EnderEye,
    /// `SpawnEggItem`: passes on the client.
    SpawnEgg,
    /// `FireworkItem`: succeeds while gliding, else passes.
    Firework,
    /// `FishingRodItem`: casts or reels in with a swing (success).
    FishingRod,
    /// `EmptyMapItem`: becomes a filled map (success).
    EmptyMap,
    /// `WritableBookItem`: opens the book screen (success).
    WritableBook,
    /// `WrittenBookItem`: success (the server opens the book).
    WrittenBook,
    /// The knowledge book (`class_3187`): the hand empties outside creative; success with a
    /// recipe list, else fails.
    KnowledgeBook,
    /// `CarrotOnAStickItem`: passes on the client.
    OnAStick,
    /// `SnowballItem`, `EggItem`, `ExperienceBottleItem`, `SplashPotionItem`,
    /// `LingeringPotionItem`: thrown (success), one item used up outside creative.
    Thrown,
    /// `EnderPearlItem`: thrown (success), one item used up outside creative, the item cooling
    /// down.
    EnderPearl,
    /// `PotionItem`: drunk.
    Drink,
    /// `ShieldItem`: raised.
    Shield,
}

/// The class that declares `item`'s use in the air (`None`: no such item).
#[must_use]
pub fn use_class(item: u16) -> Option<UseClass> {
    if item == 0 {
        // air (`class_3056`): the plain use
        return Some(UseClass::Plain);
    }
    super::Item::from_id(item)?;
    Some(match item {
        261 => UseClass::Bow,
        325..=327 => UseClass::Bucket,
        335 => UseClass::MilkBucket,
        333 | 444..=448 => UseClass::Boat,
        374 => UseClass::GlassBottle,
        111 => UseClass::LilyPad,
        381 => UseClass::EnderEye,
        383 => UseClass::SpawnEgg,
        401 => UseClass::Firework,
        346 => UseClass::FishingRod,
        395 => UseClass::EmptyMap,
        386 => UseClass::WritableBook,
        387 => UseClass::WrittenBook,
        453 => UseClass::KnowledgeBook,
        398 => UseClass::OnAStick,
        332 | 344 | 384 | 438 | 441 => UseClass::Thrown,
        368 => UseClass::EnderPearl,
        373 => UseClass::Drink,
        442 => UseClass::Shield,
        443 => UseClass::Elytra,
        298..=317 => UseClass::Armor,
        i if is_food(i) => UseClass::Food,
        _ => UseClass::Plain,
    })
}

/// The simple name of the vanilla class of `c` (the oracle facts' `use`).
#[doc(hidden)]
#[must_use]
pub fn class_names(c: UseClass) -> &'static [&'static str] {
    match c {
        UseClass::Plain => &["Item"],
        UseClass::Food => &["FoodItem"],
        UseClass::Armor => &["ArmorItem"],
        UseClass::Elytra => &["ElytraItem"],
        UseClass::Boat => &["BoatItem"],
        UseClass::Bow => &["BowItem"],
        UseClass::Bucket => &["BucketItem"],
        UseClass::MilkBucket => &["MilkBucketItem"],
        UseClass::GlassBottle => &["GlassBottleItem"],
        UseClass::LilyPad => &["LilyPadItem"],
        UseClass::EnderEye => &["EnderEyeItem"],
        UseClass::SpawnEgg => &["SpawnEggItem"],
        UseClass::Firework => &["FireworkItem"],
        UseClass::FishingRod => &["FishingRodItem"],
        UseClass::EmptyMap => &["EmptyMapItem"],
        UseClass::WritableBook => &["WritableBookItem"],
        UseClass::WrittenBook => &["WrittenBookItem"],
        UseClass::KnowledgeBook => &["class_3187"],
        UseClass::OnAStick => &["CarrotOnAStickItem"],
        UseClass::Thrown => &[
            "SnowballItem",
            "EggItem",
            "ExperienceBottleItem",
            "SplashPotionItem",
            "LingeringPotionItem",
        ],
        UseClass::EnderPearl => &["EnderPearlItem"],
        UseClass::Drink => &["PotionItem"],
        UseClass::Shield => &["ShieldItem"],
    }
}

/// The item is a `FoodItem` in the jar (its use in the air eats it; the oracle facts). Not
/// minecraft-data's food list, which names the melon block and the cake instead of the melon
/// slice and lacks carrots and potatoes.
#[must_use]
pub fn is_food(item: u16) -> bool {
    matches!(
        item,
        260 | 282
            | 297
            | 319
            | 320
            | 322
            | 349
            | 350
            | 357
            | 360
            | 363..=367
            | 375
            | 391..=394
            | 396
            | 400
            | 411..=413
            | 423
            | 424
            | 432
            | 434
            | 436
    )
}

/// Food eaten at any hunger (`FoodItem.alwaysEdible`): golden apples, chorus fruit.
#[must_use]
pub fn always_edible(item: u16) -> bool {
    matches!(item, 322 | 432)
}

/// The ammunition a bow finds anywhere in the inventory (`ArrowItem` and its subclasses: arrows,
/// spectral and tipped arrows).
#[must_use]
pub fn arrow(item: u16) -> bool {
    matches!(item, 262 | 439 | 440)
}
