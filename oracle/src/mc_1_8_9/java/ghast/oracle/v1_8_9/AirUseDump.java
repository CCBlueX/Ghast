package ghast.oracle.v1_8_9;

import ghast.oracle.Rng;
import ghast.oracle.Scenario;
import net.minecraft.block.Block;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.render.GameRenderer;
import net.minecraft.entity.player.ClientPlayerEntity;
import net.minecraft.entity.projectile.FishingBobberEntity;
import net.minecraft.item.FoodItem;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.network.Packet;
import net.minecraft.network.packet.c2s.play.PlayerInteractBlockC2SPacket;
import net.minecraft.util.hit.BlockHitResult;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.profiler.Profiler;
import net.minecraft.world.World;
import net.minecraft.world.dimension.Dimension;
import net.minecraft.world.level.LevelInfo;

import java.lang.reflect.Method;
import java.util.Arrays;
import java.util.function.Consumer;

/**
 * 1.8.9 item uses in the air through the real client: {@code air_use.jsonl.gz}.
 *
 * <p>The use key ({@code MinecraftClient.doUse}) with the items whose {@code onStartUse} does more
 * than the held-item flags say: a ray of their own with or without liquids (buckets, boats, glass
 * bottles, lily pads, spawn eggs, ender eyes), arrows (bows), hunger (food), thrown items and their
 * counts, splash and drinkable potions, the fishing rod's swing, empty maps, armor, swords,
 * books. The area {@link #AREA} is reset per case to a stone floor at y 63
 * (x -4..4, z -3..7) and gets fluids and other blocks at random cells in front of the player
 * (sources, flowing levels, ice, plants, snow, portal frames...); the player stands at x
 * -1.5..1.5, z -0.5..1 (sometimes in water), looks anywhere from straight up to straight down,
 * mostly towards the fluids; a random stack in the hand, sometimes arrows, filled buckets,
 * potions, filled maps or armor elsewhere in the inventory, sometimes a full inventory, a random
 * food level and game mode, sneaking or not, sometimes a dimension whose water vaporizes,
 * sometimes a fishing bobber of the player's. Real: the
 * crosshair ({@code GameRenderer.updateTargetedEntity}) and the use key with {@code onRightClick}
 * and {@code interactItem} (also for a null crosshair result: the key still uses the item), the
 * items' {@code onStartUse} on the client world. Faked as in {@link PlaceDump}.
 *
 * <p>First the facts: per item {@code {"type":"item","id","name","class","use","food","always",
 * "points","max"}} ({@code use}: the simple name of the class that declares {@code onStartUse}; {@code
 * food}: a {@code FoodItem}; {@code always}: its {@code alwaysEdible}; {@code points}: its hunger
 * points; {@code max}: the stack
 * size), then {@code {"type":"nobox","raws":[...]}}: every registered state whose {@code
 * getCollisionBox} is null (the rays of filled buckets pass those). Then per case the fields of
 * {@code place.jsonl.gz} (its {@code blocks} and {@code changed} over {@code "area"}) plus
 * {@code "food"}, {@code "inv"} (the other non-empty inventory slots before, {@code [[index,
 * hex]...]}, {@code PlayerInventory} indices: 0..35 main, 36..39 armor), {@code "inv_after"}
 * (every non-empty slot after, the hand included), {@code "using"} ({@code null} or {@code
 * "main"}), {@code "use_left"} (the item use ticks), {@code "screen"} (and {@code
 * "screen_error"}: the book screen needs a display, what the use did before is kept),
 * {@code "ultrawarm"}, {@code "hook"} (a bobber of the player's exists). (The client world's
 * map ids are always 0: {@code TemporaryStateManager.getInt}.)
 */
final class AirUseDump {
    private AirUseDump() {}

    static final int CASES = 3000;

    /** The region every case resets and records: {@code x0, y0, z0, x1, y1, z1}. */
    static final int[] AREA = {-8, 59, -7, 8, 72, 8};

    /** The stacks under test: {@code {id, damage}}. */
    static final int[][] HELD = {
        {325, 0}, {325, 0}, {325, 0}, {326, 0}, {326, 0}, {327, 0}, {327, 0}, {335, 0}, {333, 0}, {333, 0},
        {374, 0}, {374, 0}, {111, 0}, {111, 0}, {381, 0}, {381, 0}, {261, 0}, {261, 0}, {383, 90}, {383, 92},
        {401, 0}, {346, 0}, {346, 0}, {395, 0}, {395, 0}, {387, 0}, {368, 0}, {332, 0}, {344, 0}, {384, 0},
        {373, 0}, {373, 8193}, {373, 16385}, {373, 8197}, {373, 16389}, {260, 0}, {322, 0}, {322, 1}, {364, 0},
        {391, 0}, {392, 0}, {282, 0}, {367, 0}, {354, 0}, {357, 0}, {349, 0}, {349, 3}, {276, 0}, {268, 0},
        {307, 0}, {310, 0}, {301, 0}, {398, 0}, {280, 0}, {1, 0}, {4, 0}, {420, 0}, {421, 0}, {259, 0},
        {345, 0}, {329, 0}, {358, 0}, {403, 0}, {341, 0}, {351, 15}, {295, 0}, {338, 0}, {362, 0}, {50, 0},
        {386, 0}, {396, 0}, {373, 16},
    };

    /** Other inventory stacks: arrows, filled buckets, potions, filled maps. */
    static final int[][] OTHER = {
        {262, 0}, {262, 0}, {262, 0}, {326, 0}, {327, 0}, {373, 0}, {358, 0}, {358, 1}, {358, 3}, {4, 0}, {374, 0},
    };

    /** Armor (the armor slots, sometimes taken). */
    static final int[] ARMOR = {301, 300, 307, 310, 298, 317};

    /** Fluids and other blocks in front of the player: raw {@code id << 4 | meta}. */
    static final int[] FLUID = {
        9 << 4, 9 << 4, 9 << 4, 8 << 4, 8 << 4 | 1, 8 << 4 | 4, 8 << 4 | 7, 8 << 4 | 8, 9 << 4 | 3, 11 << 4,
        11 << 4, 10 << 4, 10 << 4 | 2, 10 << 4 | 6, 79 << 4, 174 << 4, 1 << 4, 44 << 4, 31 << 4 | 1, 0, 0, 20 << 4,
        18 << 4, 78 << 4, 78 << 4 | 3, 50 << 4 | 5, 120 << 4, 120 << 4 | 4, 107 << 4, 107 << 4 | 4, 30 << 4,
        83 << 4, 66 << 4, 38 << 4, 111 << 4, 171 << 4, 106 << 4 | 1, 55 << 4, 81 << 4, 88 << 4, 90 << 4 | 1,
        3 << 4, 12 << 4, 70 << 4, 63 << 4, 26 << 4, 64 << 4, 92 << 4,
    };

    private static Method doUse;
    private static GameRenderer renderer;

    private static int raw(World w, int x, int y, int z) {
        net.minecraft.block.BlockState s = w.getBlockState(new BlockPos(x, y, z));
        return Block.getIdByBlock(s.getBlock()) << 4 | s.getBlock().getData(s);
    }

    private static int[][] area(Harness.Run run) {
        int[][] out = new int[(AREA[3] - AREA[0] + 1) * (AREA[4] - AREA[1] + 1) * (AREA[5] - AREA[2] + 1)][];
        int k = 0;
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int y = AREA[1]; y <= AREA[4]; y++) {
                for (int z = AREA[2]; z <= AREA[5]; z++) {
                    out[k++] = new int[] {x, y, z, raw(run.world, x, y, z)};
                }
            }
        }
        return out;
    }

    static void cases(long seed, int count, Consumer<String> sink) {
        Scenario sc = new Scenario("air_use").spawn(0.5, 64, 0.5, 0, 0);
        sc.fill(-8, 63, -7, 8, 63, 8, 1, 0);
        Harness.Run run = new Harness.Run(sc);
        MinecraftClient c = MinecraftClient.getInstance();
        if (renderer == null) {
            renderer = Reflect.allocate(GameRenderer.class);
            Reflect.set(GameRenderer.class, renderer, "client", c);
            Reflect.set(GameRenderer.class, renderer, "firstPersonRenderer",
                    Reflect.allocate(net.minecraft.client.render.item.HeldItemRenderer.class));
            try {
                doUse = MinecraftClient.class.getDeclaredMethod("doUse");
                doUse.setAccessible(true);
            } catch (NoSuchMethodException e) {
                throw new IllegalStateException(e);
            }
        }
        if (c.profiler == null) {
            Reflect.set(MinecraftClient.class, c, "profiler", new Profiler());
        }
        for (Object o : Item.REGISTRY) {
            Item item = (Item) o;
            String use;
            try {
                use = item.getClass().getMethod("onStartUse", ItemStack.class, World.class,
                        net.minecraft.entity.player.PlayerEntity.class).getDeclaringClass().getSimpleName();
            } catch (NoSuchMethodException e) {
                throw new IllegalStateException(e);
            }
            boolean food = item instanceof FoodItem;
            boolean always = food && Reflect.getBoolean(FoodItem.class, item, "alwaysEdible");
            int points = food ? ((FoodItem) item).getHungerPoints(new ItemStack(item)) : 0;
            sink.accept("{\"type\":\"item\",\"id\":" + Item.getRawId(item) + ",\"name\":\""
                    + Item.REGISTRY.getIdentifier(item).getPath() + "\",\"class\":\"" + item.getClass().getSimpleName()
                    + "\",\"use\":\"" + use + "\",\"food\":" + food + ",\"always\":" + always
                    + ",\"points\":" + points + ",\"max\":" + item.getMaxCount() + "}");
        }
        // the states without a collision box (evaluated alone at a free spot of the area)
        StringBuilder nobox = new StringBuilder("{\"type\":\"nobox\",\"raws\":[");
        boolean firstBox = true;
        for (int id = 0; id < 256; id++) {
            Block reg = Block.getById(id);
            if (id != 0 && Block.getIdByBlock(reg) != id) {
                continue; // unknown ids fall back to air
            }
            for (int meta = 0; meta < 16; meta++) {
                run.setRaw(6, 70, 6, id << 4 | meta);
                BlockPos p = new BlockPos(6, 70, 6);
                net.minecraft.block.BlockState s = run.world.getBlockState(p);
                int got = Block.getIdByBlock(s.getBlock()) << 4 | s.getBlock().getData(s);
                if (got != (id << 4 | meta)) {
                    continue; // not a registered state
                }
                if (s.getBlock().getCollisionBox(run.world, p, s) == null) {
                    nobox.append(firstBox ? "" : ",").append(got);
                    firstBox = false;
                }
            }
        }
        run.setRaw(6, 70, 6, 0);
        sink.accept(nobox.append("]}").toString());
        for (int i = 0; i < count; i++) {
            sink.accept(one(run, c, new Rng(seed * 1_000_231L + i + 23), i));
        }
        ClientPlayerEntity p = run.player;
        p.input.sneaking = false;
        p.resetUseItem();
        Arrays.fill(p.inventory.main, null);
        Arrays.fill(p.inventory.armor, null);
        p.getHungerManager().setFoodLevel(20);
        c.interactionManager.setGameMode(LevelInfo.GameMode.SURVIVAL);
    }

    private static ItemStack stack(Rng r, int[] spec) {
        Item it = Item.byRawId(spec[0]);
        int n = r.chance(0.5) ? 1 : r.range(1, Math.max(1, it.getMaxCount()));
        return new ItemStack(it, n, spec[1]);
    }

    private static String one(Harness.Run run, MinecraftClient c, Rng r, int index) {
        ClientPlayerEntity player = run.player;
        player.resetUseItem();
        Arrays.fill(player.inventory.main, null);
        Arrays.fill(player.inventory.armor, null);
        player.fishHook = null;
        c.currentScreen = null;
        // everything an item's ray reaches back to the scenario's world: what an earlier case
        // poured or drained there is gone
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int z = AREA[2]; z <= AREA[5]; z++) {
                for (int y = AREA[1]; y <= AREA[4]; y++) {
                    run.world.removeBlockEntity(new BlockPos(x, y, z));
                    boolean floor = y == 63 && x >= -4 && x <= 4 && z >= -3 && z <= 7;
                    run.setRaw(x, y, z, floor ? (r.chance(0.05) ? PlaceDump.AROUND[r.nextInt(PlaceDump.AROUND.length)] : 1 << 4) : 0);
                }
            }
        }
        // a pool at y 64 (sometimes y 63 too, in place of the floor) and single cells
        if (r.chance(0.45)) {
            int f = r.pick(FLUID);
            int x0 = r.range(-4, 0), x1 = r.range(0, 4), z0 = r.range(1, 4), z1 = r.range(3, 6);
            for (int x = x0; x <= x1; x++) {
                for (int z = z0; z <= z1; z++) {
                    run.setRaw(x, 64, z, r.chance(0.85) ? f : r.pick(FLUID));
                    if (r.chance(0.3)) {
                        run.setRaw(x, 63, z, r.pick(FLUID));
                    }
                }
            }
        }
        for (int k = r.nextInt(14); k > 0; k--) {
            run.setRaw(r.range(-4, 4), r.range(63, 67), r.range(-2, 6), r.pick(FLUID));
        }
        double m = r.nextDouble();
        LevelInfo.GameMode mode = m < 0.5 ? LevelInfo.GameMode.SURVIVAL : m < 0.75 ? LevelInfo.GameMode.CREATIVE
                : m < 0.9 ? LevelInfo.GameMode.ADVENTURE : LevelInfo.GameMode.SPECTATOR;
        c.interactionManager.setGameMode(mode);
        boolean sneaking = r.chance(0.2);
        player.input.sneaking = sneaking;
        int food = r.chance(0.5) ? 20 : r.nextInt(21);
        player.getHungerManager().setFoodLevel(food);
        ItemStack held = r.chance(0.96) ? stack(r, HELD[r.nextInt(HELD.length)]) : null;
        player.inventory.selectedSlot = r.nextInt(9);
        player.inventory.main[player.inventory.selectedSlot] = held;
        for (int k = r.chance(0.5) ? r.nextInt(4) + 1 : 0; k > 0; k--) {
            int s = r.nextInt(36);
            if (s != player.inventory.selectedSlot) {
                player.inventory.main[s] = stack(r, OTHER[r.nextInt(OTHER.length)]);
            }
        }
        if (r.chance(0.3)) {
            int a = r.pick(ARMOR);
            Item it = Item.byRawId(a);
            int slot = net.minecraft.entity.mob.MobEntity.getEquipableSlot(new ItemStack(it)) - 1;
            player.inventory.armor[slot] = new ItemStack(it, 1, 0);
        }
        if (r.chance(0.08)) {
            // a full inventory (a filled bucket, bottle or map that does not fit is dropped)
            for (int k = 0; k < 36; k++) {
                if (k != player.inventory.selectedSlot && player.inventory.main[k] == null) {
                    player.inventory.main[k] = new ItemStack(Item.byRawId(4), 64, 0);
                }
            }
        }
        boolean ultrawarm = r.chance(0.08);
        Dimension dim = run.world.dimension;
        Reflect.set(Dimension.class, dim, "waterVaporizes", ultrawarm);
        double px = -1.5 + r.nextDouble() * 3.0, py = 64.0, pz = -0.5 + r.nextDouble() * 1.5;
        boolean wet = r.chance(0.1);
        for (int y = 64; y <= 65; y++) {
            run.setRaw((int) Math.floor(px), y, (int) Math.floor(pz), wet ? 9 << 4 : 0);
        }
        player.updatePosition(px, py, pz);
        player.prevX = px;
        player.prevY = py;
        player.prevZ = pz;
        player.onGround = true;
        boolean hook = r.chance(0.3);
        if (hook) {
            new FishingBobberEntity(run.world, px, py + 1.0, pz + 3.0, player);
        }
        float yaw = r.chance(0.75) ? (float) ((r.nextDouble() - 0.5) * 140.0) : (float) ((r.nextDouble() - 0.5) * 360.0);
        float pitch = r.chance(0.7) ? (float) (r.nextDouble() * 75.0) : (float) ((r.nextDouble() - 0.5) * 180.0);
        player.yaw = yaw;
        player.pitch = pitch;
        player.prevYaw = yaw;
        player.prevPitch = pitch;
        player.headYaw = yaw;

        StringBuilder b = new StringBuilder(8192);
        b.append("{\"case\":").append(index).append(",\"mode\":\"").append(mode.getName()).append("\",\"sneaking\":").append(sneaking);
        b.append(",\"pos\":[").append(f64(px)).append(',').append(f64(py)).append(',').append(f64(pz)).append(']');
        b.append(",\"yaw\":").append(f32(yaw)).append(",\"pitch\":").append(f32(pitch));
        b.append(",\"selected\":").append(player.inventory.selectedSlot);
        b.append(",\"food\":").append(food);
        b.append(",\"ultrawarm\":").append(ultrawarm).append(",\"hook\":").append(hook);
        b.append(",\"held\":\"").append(ClickDump.hex(held)).append('"');
        b.append(",\"offhand\":\"ffff\"");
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
        c.gameRenderer = renderer;
        c.particleManager = SilentParticleManager.create();
        CapturingNetworkHandler net = run.net;
        String error = null;
        try {
            // what the client did before the click: the last tick's move queried the blocks
            // around the player's box (shared bounds of some blocks), then the frame's crosshair
            run.world.doesBoxCollide(player, player.getBoundingBox().stretch(0.0, -0.0784000015258789, 0.0));
            c.result = null;
            renderer.updateTargetedEntity(1.0F);
            BlockHitResult t = c.result;
            b.append(",\"target\":");
            if (t == null) {
                b.append("null");
            } else {
                b.append("{\"type\":\"").append(t.type.name()).append('"');
                if (t.type == BlockHitResult.Type.BLOCK) {
                    BlockPos tp = t.getBlockPos();
                    b.append(",\"pos\":[").append(tp.getX()).append(',').append(tp.getY()).append(',').append(tp.getZ())
                            .append("],\"face\":").append(t.direction.getId());
                }
                if (t.pos != null) {
                    b.append(",\"hit\":[").append(f64(t.pos.x)).append(',').append(f64(t.pos.y)).append(',').append(f64(t.pos.z)).append(']');
                }
                b.append('}');
            }
            Method sync = c.interactionManager.getClass().getDeclaredMethod("syncSelectedSlot");
            sync.setAccessible(true);
            sync.invoke(c.interactionManager);
            net.sent.clear();
            Reflect.setInt(MinecraftClient.class, c, "blockPlaceDelay", 0);
            // (a null result still uses the item: `doUse` only logs it)
            try {
                doUse.invoke(c);
            } catch (java.lang.reflect.InvocationTargetException e) {
                // the book screen needs a display: what it did before is kept
                if (c.currentScreen == null) {
                    throw e;
                }
                error = e.getCause().getClass().getSimpleName();
            }
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("case " + index, e);
        } finally {
            c.gameRenderer = (GameRenderer) was;
            c.particleManager = particles;
            Reflect.set(Dimension.class, dim, "waterVaporizes", false);
        }
        b.append(",\"packets\":[");
        for (int k = 0; k < net.sent.size(); k++) {
            Packet<?> p = net.sent.get(k);
            b.append(k > 0 ? "," : "").append('"');
            if (p instanceof PlayerInteractBlockC2SPacket q) {
                b.append('p').append(PlaceDump.body(q));
            } else {
                b.append("o:").append(p.getClass().getSimpleName());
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
        b.append(",\"slot_after\":\"").append(ClickDump.hex(player.inventory.main[player.inventory.selectedSlot])).append('"');
        b.append(",\"inv_after\":").append(inventory(player, false));
        b.append(",\"using\":").append(player.isUsingItem() ? "\"main\"" : "null");
        b.append(",\"use_left\":").append(player.getItemUseTicks());
        b.append(",\"screen\":").append(c.currentScreen == null ? "null" : "\"" + c.currentScreen.getClass().getSimpleName() + "\"");
        if (error != null) {
            b.append(",\"screen_error\":\"").append(error).append('"');
        }
        b.append('}');
        player.resetUseItem();
        player.fishHook = null;
        c.currentScreen = null;
        return b.toString();
    }

    /** The non-empty slots ({@code PlayerInventory} indices); {@code others}: without the hand. */
    private static String inventory(ClientPlayerEntity p, boolean others) {
        StringBuilder s = new StringBuilder("[");
        boolean first = true;
        for (int k = 0; k < 40; k++) {
            if (others && k == p.inventory.selectedSlot) {
                continue;
            }
            ItemStack st = p.inventory.getInvStack(k);
            if (st != null) {
                s.append(first ? "" : ",").append('[').append(k).append(",\"").append(ClickDump.hex(st)).append("\"]");
                first = false;
            }
        }
        return s.append(']').toString();
    }

    private static String f64(double d) {
        return "[" + d + ",\"" + Long.toHexString(Double.doubleToRawLongBits(d)) + "\"]";
    }

    private static String f32(float f) {
        return "[" + f + ",\"" + Integer.toHexString(Float.floatToRawIntBits(f)) + "\"]";
    }
}
