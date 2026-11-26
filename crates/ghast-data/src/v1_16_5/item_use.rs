//! The 1.16.5 item classes by what their use in the air (`Item.use`, the right click that no
//! block or entity took) does on the client. Each item's class is the class that declares its
//! `use` in the real game (oracle facts `{"type":"item","use"}` of `air_use.jsonl.gz`,
//! `tests/oracle_air_use_1_16.rs` checks every item against them).

use super::Item;

/// The class that declares an item's `use` (`Item.use` for the items without their own).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UseClass {
    /// `Item.use`: food is eaten (when the player can eat it), anything else passes.
    Plain,
    /// `ArmorItem`: puts the piece on.
    Armor,
    /// `ElytraItem`: puts the elytra on.
    Elytra,
    /// `BoatItem`: a boat where its own ray (any fluid) hits.
    Boat,
    /// `BowItem`: drawn with arrows anywhere in the inventory or in creative, else fails.
    Bow,
    /// `CrossbowItem`: shoots a charged crossbow, loads one with ammunition, else fails.
    Crossbow,
    /// `BucketItem` (also the fish buckets): fills or pours where its own ray hits.
    Bucket,
    /// `MilkBucketItem`: drunk.
    MilkBucket,
    /// `GlassBottleItem`: filled where its own ray (still fluids) hits water.
    GlassBottle,
    /// `LilyPadItem`: placed above where its own ray (still fluids) hits.
    LilyPad,
    /// `EnderEyeItem`: held (the server throws it) unless its own ray hits an end portal frame.
    EnderEye,
    /// `SpawnEggItem`: succeeds when its own ray (still fluids) hits a block.
    SpawnEgg,
    /// `FireworkItem`: succeeds while gliding, else passes.
    Firework,
    /// `FishingRodItem`: casts or reels in (success).
    FishingRod,
    /// `EmptyMapItem`: becomes a filled map (success).
    EmptyMap,
    /// `WritableBookItem`: opens the book screen (success).
    WritableBook,
    /// `WrittenBookItem`: success (the server opens the book).
    WrittenBook,
    /// `KnowledgeBookItem`: success with a recipe list, else fails.
    KnowledgeBook,
    /// `OnAStickItem`: passes on the client.
    OnAStick,
    /// `SnowballItem`, `EggItem`, `ExperienceBottleItem`, `SplashPotionItem`,
    /// `LingeringPotionItem`: thrown (success).
    Thrown,
    /// `EnderPearlItem`: thrown (success), the item cooling down.
    EnderPearl,
    /// `PotionItem`, `HoneyBottleItem`: drunk.
    Drink,
    /// `ShieldItem`: raised.
    Shield,
    /// `TridentItem`: drawn (not with riptide out of water and rain, not about to break).
    Trident,
}

/// The class that declares `item`'s `use` (`None`: no such item).
#[must_use]
pub fn use_class(item: u16) -> Option<UseClass> {
    let i = Item::from_id(item)?;
    let n = i.info().name;
    Some(match n {
        "bow" => UseClass::Bow,
        "crossbow" => UseClass::Crossbow,
        "bucket" | "water_bucket" | "lava_bucket" => UseClass::Bucket,
        n if n.ends_with("fish_bucket")
            || matches!(n, "pufferfish_bucket" | "salmon_bucket" | "cod_bucket") =>
        {
            UseClass::Bucket
        }
        "milk_bucket" => UseClass::MilkBucket,
        n if n.ends_with("_boat") => UseClass::Boat,
        "glass_bottle" => UseClass::GlassBottle,
        "lily_pad" => UseClass::LilyPad,
        "ender_eye" => UseClass::EnderEye,
        n if n.ends_with("_spawn_egg") => UseClass::SpawnEgg,
        "firework_rocket" => UseClass::Firework,
        "fishing_rod" => UseClass::FishingRod,
        "map" => UseClass::EmptyMap,
        "writable_book" => UseClass::WritableBook,
        "written_book" => UseClass::WrittenBook,
        "knowledge_book" => UseClass::KnowledgeBook,
        "carrot_on_a_stick" | "warped_fungus_on_a_stick" => UseClass::OnAStick,
        "snowball" | "egg" | "experience_bottle" | "splash_potion" | "lingering_potion" => {
            UseClass::Thrown
        }
        "ender_pearl" => UseClass::EnderPearl,
        "potion" | "honey_bottle" => UseClass::Drink,
        "shield" => UseClass::Shield,
        "trident" => UseClass::Trident,
        "elytra" => UseClass::Elytra,
        "turtle_helmet" => UseClass::Armor,
        n if n.ends_with("_helmet")
            || n.ends_with("_chestplate")
            || n.ends_with("_leggings")
            || n.ends_with("_boots") =>
        {
            UseClass::Armor
        }
        _ => UseClass::Plain,
    })
}

/// The simple name of the vanilla class of `c` (the oracle facts' `use`).
#[doc(hidden)]
#[must_use]
pub fn class_names(c: UseClass) -> &'static [&'static str] {
    match c {
        UseClass::Plain => &["Item"],
        UseClass::Armor => &["ArmorItem"],
        UseClass::Elytra => &["ElytraItem"],
        UseClass::Boat => &["BoatItem"],
        UseClass::Bow => &["BowItem"],
        UseClass::Crossbow => &["CrossbowItem"],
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
        UseClass::KnowledgeBook => &["KnowledgeBookItem"],
        UseClass::OnAStick => &["OnAStickItem"],
        UseClass::Thrown => &[
            "SnowballItem",
            "EggItem",
            "ExperienceBottleItem",
            "SplashPotionItem",
            "LingeringPotionItem",
        ],
        UseClass::EnderPearl => &["EnderPearlItem"],
        UseClass::Drink => &["PotionItem", "HoneyBottleItem"],
        UseClass::Shield => &["ShieldItem"],
        UseClass::Trident => &["TridentItem"],
    }
}

/// The item is food in the jar (`Item.isFood`: it has a food component), which its plain `use`
/// eats. minecraft-data's food list also names the cake, a block item eaten as a block.
#[must_use]
pub fn is_food(item: u16) -> bool {
    super::food(item).is_some() && Item::from_id(item).is_some_and(|i| i.info().name != "cake")
}

/// Food eaten at any hunger (`FoodComponent.isAlwaysEdible`).
#[must_use]
pub fn always_edible(item: u16) -> bool {
    Item::from_id(item).is_some_and(|i| {
        matches!(
            i.info().name,
            "golden_apple" | "enchanted_golden_apple" | "chorus_fruit"
        )
    })
}

/// The ammunition a bow or crossbow finds anywhere in the inventory (`ItemTags.ARROWS`).
#[must_use]
pub fn arrow(item: u16) -> bool {
    Item::from_id(item)
        .is_some_and(|i| matches!(i.info().name, "arrow" | "spectral_arrow" | "tipped_arrow"))
}

/// The ammunition a crossbow also takes from either hand (`CrossbowItem.getHeldProjectiles`:
/// arrows and firework rockets).
#[must_use]
pub fn crossbow_held_ammo(item: u16) -> bool {
    arrow(item) || Item::from_id(item).is_some_and(|i| i.info().name == "firework_rocket")
}
