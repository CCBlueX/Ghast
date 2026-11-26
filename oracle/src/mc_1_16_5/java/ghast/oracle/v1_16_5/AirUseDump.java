package ghast.oracle.v1_16_5;

import ghast.oracle.Rng;
import ghast.oracle.Scenario;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.network.ClientPlayerEntity;
import net.minecraft.entity.EntityPose;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.nbt.StringNbtReader;
import net.minecraft.network.Packet;
import net.minecraft.network.packet.c2s.play.PlayerInteractBlockC2SPacket;
import net.minecraft.util.Hand;
import net.minecraft.util.hit.BlockHitResult;
import net.minecraft.util.hit.HitResult;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.registry.Registry;
import net.minecraft.world.GameMode;

import java.lang.reflect.Method;
import java.util.Map;
import java.util.function.Consumer;

/**
 * 1.16.5 item uses in the air through the real client: {@code air_use.jsonl.gz}.
 *
 * <p>The use key ({@code MinecraftClient.doItemUse}) with the items whose use depends on more than
 * the stack: a ray of their own with or without fluids (buckets, boats, bottles, lily pads, spawn
 * eggs, ender eyes), ammunition (bows, crossbows), hunger (food). Not the writable book: its use
 * opens the book screen, which needs the window this headless client has not. The area of
 * {@link PlaceDump} (x -4..4, y 63..69, z -2..6, a stone floor at y 63) gets fluids and plants in
 * water at random cells in front of the player (sources, flowing levels, waterlogged blocks,
 * kelp, seagrass, bubble columns, ice, solid blocks), the player stands at z -0.5..1 (sometimes
 * in water) and looks anywhere from straight up to straight down, mostly towards the fluids; a
 * random stack in the main hand and sometimes in the off hand, sometimes arrows or rockets
 * elsewhere in the inventory, a random food level, a random game mode, sneaking or not. Real:
 * the crosshair ({@code updateTargetedEntity}) and the use key with every hand's {@code
 * interactBlock} / {@code interactItem}, the items' {@code use} on the client world. Faked as in
 * {@link PlaceDump}.
 *
 * <p>First one facts line per item: {@code {"type":"item","id","name","class","use","food","always"}}
 * ({@code use}: the simple name of the class that declares the item's {@code use}; {@code food}:
 * {@code isFood}; {@code always}: food eaten at any hunger). Then per case the fields of
 * {@code place.jsonl.gz} (its {@code blocks} and {@code changed} over {@code "area"}: every
 * block an item's ray can reach, reset to the scenario's world before each case) plus {@code "food"} (the food level), {@code "inv"} (the other non-empty
 * inventory slots before, {@code [[index, hex]...]}, {@code PlayerInventory} indices),
 * {@code "inv_after"} (every non-empty slot after, the hands included), {@code "using"} ({@code
 * null}, {@code "main"} or {@code "off"}: the hand the client is using after the key) and
 * {@code "use_left"} (its {@code itemUseTimeLeft}).
 */
final class AirUseDump {
    private AirUseDump() {}

    static final int CASES = 3000;

    /** The region every case resets and records: {@code x0, y0, z0, x1, y1, z1}. */
    static final int[] AREA = {-7, 60, -6, 7, 71, 8};

    private static int[][] area(Harness.Run run) {
        int[][] out = new int[(AREA[3] - AREA[0] + 1) * (AREA[4] - AREA[1] + 1) * (AREA[5] - AREA[2] + 1)][];
        int k = 0;
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int y = AREA[1]; y <= AREA[4]; y++) {
                for (int z = AREA[2]; z <= AREA[5]; z++) {
                    out[k++] = new int[] {x, y, z, States.id(run.world.getBlockState(new BlockPos(x, y, z)))};
                }
            }
        }
        return out;
    }

    /** The stacks under test (the main hand; the off hand draws from these and the ammunition). */
    static final String[] HELD = {
        "bucket", "bucket", "water_bucket", "water_bucket", "lava_bucket", "lava_bucket", "milk_bucket",
        "cod_bucket", "oak_boat", "oak_boat", "birch_boat", "glass_bottle", "glass_bottle", "lily_pad", "lily_pad",
        "ender_eye", "ender_eye", "bow", "bow", "crossbow", "crossbow", "trident", "pig_spawn_egg", "cow_spawn_egg",
        "firework_rocket", "fishing_rod", "map", "written_book", "knowledge_book", "ender_pearl",
        "snowball", "egg", "experience_bottle", "splash_potion", "potion", "honey_bottle", "apple", "golden_apple",
        "chorus_fruit", "cooked_beef", "carrot", "potato", "sweet_berries", "suspicious_stew", "shield",
        "iron_chestplate", "elytra", "carrot_on_a_stick", "warped_fungus_on_a_stick", "stick", "stone",
        "totem_of_undying", "lead", "name_tag",
    };

    static final String[] AMMO = {"arrow", "arrow", "spectral_arrow", "tipped_arrow", "firework_rocket"};

    static final String[] FLUID = {
        "water", "water", "water", "water[level=1]", "water[level=4]", "water[level=7]", "water[level=8]", "lava",
        "lava", "lava[level=2]", "lava[level=6]", "oak_slab[waterlogged=true]", "oak_slab[type=top,waterlogged=true]",
        "oak_stairs[waterlogged=true]", "oak_fence[waterlogged=true]", "kelp", "kelp_plant", "seagrass",
        "tall_seagrass", "bubble_column", "ice", "packed_ice", "stone", "oak_slab", "grass", "tall_grass", "air",
        "glass", "oak_leaves", "snow", "torch", "end_portal_frame", "end_portal_frame[eye=true]",
    };

    private static Method syncSelectedSlot() {
        return PlaceDump.syncSelectedSlot;
    }

    static void cases(long seed, int count, Consumer<String> sink) {
        Harness.init();
        Scenario sc = new Scenario("air_use").spawn(0.5, 64, 0.5, 0, 0);
        sc.fill(-4, 63, -3, 4, 63, 7, States.id("minecraft:stone"), 0);
        Harness.Run run = new Harness.Run(sc);
        MinecraftClient c = MinecraftClient.getInstance();
        PlaceDump.prepare(c);
        for (Item item : Registry.ITEM) {
            String use;
            try {
                use = item.getClass().getMethod("use", net.minecraft.world.World.class,
                        net.minecraft.entity.player.PlayerEntity.class, Hand.class).getDeclaringClass().getSimpleName();
            } catch (NoSuchMethodException e) {
                throw new IllegalStateException(e);
            }
            sink.accept("{\"type\":\"item\",\"id\":" + Registry.ITEM.getRawId(item) + ",\"name\":\""
                    + Registry.ITEM.getId(item).getPath() + "\",\"class\":\"" + item.getClass().getSimpleName()
                    + "\",\"use\":\"" + use + "\",\"food\":" + item.isFood()
                    + ",\"always\":" + (item.isFood() && item.getFoodComponent().isAlwaysEdible()) + "}");
        }
        for (int i = 0; i < count; i++) {
            sink.accept(one(run, c, new Rng(seed * 1_000_211L + i + 17), i));
        }
        ClientPlayerEntity p = run.player;
        p.input.sneaking = false;
        p.setPose(EntityPose.STANDING);
        p.clearActiveItem();
        p.inventory.clear();
        p.getHungerManager().setFoodLevel(20);
        c.interactionManager.setGameMode(GameMode.SURVIVAL);
    }

    private static ItemStack stack(Rng r, String name) {
        Item it = PlaceDump.item(name);
        int n = r.chance(0.5) ? 1 : r.range(1, Math.max(1, it.getMaxCount()));
        ItemStack s = new ItemStack(it, n);
        try {
            if (name.equals("crossbow") && r.chance(0.3)) {
                s.setTag(StringNbtReader.parse("{Charged:1b,ChargedProjectiles:[{id:\"minecraft:arrow\",Count:1b}]}"));
            } else if (name.equals("knowledge_book") && r.chance(0.6)) {
                s.setTag(StringNbtReader.parse("{Recipes:[\"minecraft:stick\"]}"));
            }
        } catch (com.mojang.brigadier.exceptions.CommandSyntaxException e) {
            throw new IllegalStateException(e);
        }
        return s;
    }

    private static String one(Harness.Run run, MinecraftClient c, Rng r, int index) {
        ClientPlayerEntity player = run.player;
        player.clearActiveItem();
        player.inventory.clear();
        @SuppressWarnings("unchecked")
        Map<Item, ?> cooldowns = (Map<Item, ?>) Reflect.get(net.minecraft.entity.player.ItemCooldownManager.class,
                player.getItemCooldownManager(), "entries");
        cooldowns.clear();
        c.currentScreen = null;
        // everything an item's ray reaches (5 blocks from the eyes) back to the scenario's
        // world: what an earlier case poured or drained there is gone
        int stone = PlaceDump.state("stone");
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int z = AREA[2]; z <= AREA[5]; z++) {
                for (int y = AREA[1]; y <= AREA[4]; y++) {
                    run.world.removeBlockEntity(new BlockPos(x, y, z));
                    boolean floor = y == 63 && x >= -4 && x <= 4 && z >= -3 && z <= 7;
                    PlaceDump.set(run, x, y, z, floor ? stone : 0);
                }
            }
        }
        for (int x = -4; x <= 4; x++) {
            for (int z = -2; z <= 6; z++) {
                for (int y = 63; y <= 69; y++) {
                    run.world.removeBlockEntity(new BlockPos(x, y, z));
                }
                PlaceDump.set(run, x, 63, z, r.chance(0.1) ? PlaceDump.state(PlaceDump.pick(r, PlaceDump.AROUND)) : PlaceDump.state("stone"));
                for (int y = 64; y <= 69; y++) {
                    PlaceDump.set(run, x, y, z, 0);
                }
            }
        }
        // the fluids: a pool at y 64 (sometimes y 63 too, in place of the floor) and single cells
        if (r.chance(0.4)) {
            String f = PlaceDump.pick(r, FLUID);
            int x0 = r.range(-4, 0), x1 = r.range(0, 4), z0 = r.range(1, 4), z1 = r.range(3, 6);
            for (int x = x0; x <= x1; x++) {
                for (int z = z0; z <= z1; z++) {
                    PlaceDump.set(run, x, 64, z, PlaceDump.state(r.chance(0.85) ? f : PlaceDump.pick(r, FLUID)));
                    if (r.chance(0.3)) {
                        PlaceDump.set(run, x, 63, z, PlaceDump.state(PlaceDump.pick(r, FLUID)));
                    }
                }
            }
        }
        for (int k = r.nextInt(14); k > 0; k--) {
            int x = r.range(-4, 4), y = r.range(63, 67), z = r.range(-2, 6);
            PlaceDump.set(run, x, y, z, PlaceDump.state(PlaceDump.pick(r, FLUID)));
        }
        double m = r.nextDouble();
        GameMode mode = m < 0.5 ? GameMode.SURVIVAL : m < 0.75 ? GameMode.CREATIVE : m < 0.9 ? GameMode.ADVENTURE : GameMode.SPECTATOR;
        c.interactionManager.setGameMode(mode);
        boolean sneaking = r.chance(0.2);
        player.input.sneaking = sneaking;
        player.setPose(sneaking && mode != GameMode.SPECTATOR ? EntityPose.CROUCHING : EntityPose.STANDING);
        int food = r.chance(0.5) ? 20 : r.nextInt(21);
        player.getHungerManager().setFoodLevel(food);
        ItemStack held = r.chance(0.95) ? stack(r, PlaceDump.pick(r, HELD)) : ItemStack.EMPTY;
        player.inventory.selectedSlot = r.nextInt(9);
        player.inventory.main.set(player.inventory.selectedSlot, held);
        ItemStack off = ItemStack.EMPTY;
        if (r.chance(0.35)) {
            off = stack(r, r.chance(0.25) ? PlaceDump.pick(r, AMMO) : PlaceDump.pick(r, HELD));
        }
        player.inventory.offHand.set(0, off);
        if (r.chance(0.4)) {
            int k = r.nextInt(36);
            if (k != player.inventory.selectedSlot) {
                player.inventory.main.set(k, stack(r, PlaceDump.pick(r, AMMO)));
            }
        }
        if (r.chance(0.1)) {
            int k = r.nextInt(36);
            if (k != player.inventory.selectedSlot) {
                player.inventory.main.set(k, stack(r, r.chance(0.5) ? "water_bucket" : "potion"));
            }
        }
        if (r.chance(0.08)) {
            // a full inventory (what a filled bucket or bottle does not fit into is dropped)
            for (int k = 0; k < 36; k++) {
                if (k != player.inventory.selectedSlot && player.inventory.main.get(k).isEmpty()) {
                    player.inventory.main.set(k, new ItemStack(PlaceDump.item("cobblestone"), 64));
                }
            }
        }
        double px = -1.5 + r.nextDouble() * 3.0, py = 64.0, pz = -0.5 + r.nextDouble() * 1.5;
        boolean wet = r.chance(0.1);
        for (int y = 64; y <= 65; y++) {
            PlaceDump.set(run, (int) Math.floor(px), y, (int) Math.floor(pz), wet ? PlaceDump.state("water") : 0);
        }
        player.updatePosition(px, py, pz);
        player.setOnGround(true);
        float yaw = r.chance(0.75) ? (float) ((r.nextDouble() - 0.5) * 140.0) : (float) ((r.nextDouble() - 0.5) * 360.0);
        float pitch = r.chance(0.7) ? (float) (r.nextDouble() * 75.0) : (float) ((r.nextDouble() - 0.5) * 180.0);
        player.yaw = yaw;
        player.pitch = pitch;
        player.prevYaw = yaw;
        player.prevPitch = pitch;
        player.headYaw = yaw;

        StringBuilder b = new StringBuilder(4096);
        b.append("{\"case\":").append(index).append(",\"mode\":\"").append(mode.getName()).append("\",\"sneaking\":").append(sneaking);
        b.append(",\"pos\":[").append(PlaceDump.f64(px)).append(',').append(PlaceDump.f64(py)).append(',').append(PlaceDump.f64(pz)).append(']');
        b.append(",\"yaw\":").append(PlaceDump.f32(yaw)).append(",\"pitch\":").append(PlaceDump.f32(pitch));
        b.append(",\"selected\":").append(player.inventory.selectedSlot);
        b.append(",\"food\":").append(food);
        b.append(",\"held\":\"").append(ClickDump.hex(held)).append('"');
        b.append(",\"offhand\":\"").append(ClickDump.hex(off)).append('"');
        b.append(",\"inv\":").append(inventory(player, true));
        b.append(",\"area\":[").append(AREA[0]).append(',').append(AREA[1]).append(',').append(AREA[2]).append(',')
                .append(AREA[3]).append(',').append(AREA[4]).append(',').append(AREA[5]).append(']');
        int[][] before = area(run);
        b.append(",\"blocks\":[");
        boolean first = true;
        for (int[] q : before) {
            if (q[3] != 0) {
                b.append(first ? "" : ",").append('[').append(q[0]).append(',').append(q[1]).append(',').append(q[2]).append(',').append(q[3]).append(']');
                first = false;
            }
        }
        b.append(']');

        Object was = c.gameRenderer;
        net.minecraft.client.particle.ParticleManager particles = c.particleManager;
        Reflect.set(MinecraftClient.class, c, "gameRenderer", PlaceDump.renderer);
        Reflect.set(MinecraftClient.class, c, "particleManager", SilentParticleManager.get());
        CapturingConnection net = Harness.connection;
        try {
            c.crosshairTarget = null;
            PlaceDump.renderer.updateTargetedEntity(1.0F);
            HitResult t = c.crosshairTarget;
            b.append(",\"target\":");
            if (t == null) {
                b.append("null");
            } else {
                b.append("{\"type\":\"").append(t.getType().name()).append('"');
                if (t instanceof BlockHitResult bh && t.getType() == HitResult.Type.BLOCK) {
                    BlockPos tp = bh.getBlockPos();
                    b.append(",\"pos\":[").append(tp.getX()).append(',').append(tp.getY()).append(',').append(tp.getZ())
                            .append("],\"face\":").append(bh.getSide().getId()).append(",\"inside\":").append(bh.isInsideBlock());
                }
                b.append(",\"hit\":[").append(PlaceDump.f64(t.getPos().x)).append(',').append(PlaceDump.f64(t.getPos().y)).append(',')
                        .append(PlaceDump.f64(t.getPos().z)).append(']');
                b.append('}');
            }
            syncSelectedSlot().invoke(c.interactionManager);
            net.sent.clear();
            Reflect.setInt(MinecraftClient.class, c, "itemUseCooldown", 0);
            if (t != null) {
                PlaceDump.doItemUse.invoke(c);
            }
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("case " + index, e);
        } finally {
            Reflect.set(MinecraftClient.class, c, "gameRenderer", was);
            Reflect.set(MinecraftClient.class, c, "particleManager", particles);
        }
        b.append(",\"packets\":[");
        for (int k = 0; k < net.sent.size(); k++) {
            Packet<?> p = net.sent.get(k);
            b.append(k > 0 ? "," : "").append('"');
            if (p instanceof PlayerInteractBlockC2SPacket q) {
                b.append('p').append(PlaceDump.body(q));
            } else {
                b.append("o:").append(p.getClass().getSimpleName()).append(':').append(PlaceDump.body(p));
            }
            b.append('"');
        }
        b.append(']');
        net.sent.clear();
        int[][] after = area(run);
        b.append(",\"changed\":[");
        first = true;
        for (int k = 0; k < before.length; k++) {
            if (before[k][3] != after[k][3]) {
                int[] q = after[k];
                b.append(first ? "" : ",").append('[').append(q[0]).append(',').append(q[1]).append(',').append(q[2]).append(',')
                        .append(before[k][3]).append(',').append(q[3]).append(']');
                first = false;
            }
        }
        b.append(']');
        b.append(",\"slot_after\":\"").append(ClickDump.hex(player.inventory.main.get(player.inventory.selectedSlot))).append('"');
        b.append(",\"offhand_after\":\"").append(ClickDump.hex(player.inventory.offHand.get(0))).append('"');
        b.append(",\"inv_after\":").append(inventory(player, false));
        b.append(",\"using\":");
        if (player.isUsingItem()) {
            b.append(player.getActiveHand() == Hand.MAIN_HAND ? "\"main\"" : "\"off\"");
        } else {
            b.append("null");
        }
        b.append(",\"use_left\":").append(player.getItemUseTimeLeft());
        b.append(",\"screen\":").append(c.currentScreen == null ? "null" : "\"" + c.currentScreen.getClass().getSimpleName() + "\"");
        b.append('}');
        player.clearActiveItem();
        c.currentScreen = null;
        return b.toString();
    }

    /** The non-empty slots ({@code PlayerInventory} indices); {@code others}: without the hands. */
    private static String inventory(ClientPlayerEntity p, boolean others) {
        StringBuilder s = new StringBuilder("[");
        boolean first = true;
        for (int k = 0; k < p.inventory.size(); k++) {
            if (others && (k == p.inventory.selectedSlot || k == 40)) {
                continue;
            }
            ItemStack st = p.inventory.getStack(k);
            if (!st.isEmpty()) {
                s.append(first ? "" : ",").append('[').append(k).append(",\"").append(ClickDump.hex(st)).append("\"]");
                first = false;
            }
        }
        return s.append(']').toString();
    }
}
