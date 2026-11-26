package ghast.oracle.v1_12_2;

import ghast.oracle.Rng;
import ghast.oracle.Scenario;
import io.netty.buffer.Unpooled;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.render.GameRenderer;
import net.minecraft.client.render.item.HeldItemRenderer;
import net.minecraft.entity.player.ClientPlayerEntity;
import net.minecraft.item.FoodItem;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.nbt.StringNbtReader;
import net.minecraft.network.Packet;
import net.minecraft.network.packet.c2s.play.PlayerInteractBlockC2SPacket;
import net.minecraft.util.Hand;
import net.minecraft.util.PacketByteBuf;
import net.minecraft.util.hit.BlockHitResult;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.profiler.Profiler;
import net.minecraft.world.GameMode;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.reflect.Method;
import java.util.Map;
import java.util.function.Consumer;

/**
 * 1.12.2 item uses in the air through the real client: {@code air_use.jsonl.gz}.
 *
 * <p>The use key ({@code MinecraftClient.doUse}) with the items whose use depends on more than the
 * stack: a ray of their own with or without fluids ({@code Item.onHit}: buckets, bottles, lily
 * pads, spawn eggs, ender eyes; the boat's own ray), ammunition (bows), hunger (food), the
 * creative abilities. Not the writable book: its use opens the book screen, which needs the
 * window this headless client has not. The area of {@link PlaceDump} (x -4..4, y 63..69, z
 * -2..6, a stone floor at y 63) gets fluids, ice, plants and blocks without a collision box at
 * random cells in front of the player (sources and flowing levels of both fluid blocks, falling
 * water, lava), the player stands at z -0.5..1 (sometimes in water) and looks anywhere from
 * straight up to straight down, mostly towards the fluids; a random stack in the main hand and
 * sometimes in the off hand, sometimes arrows elsewhere in the inventory or a full inventory, a
 * random food level, a random game mode, sneaking or not. Real: the crosshair ({@code
 * GameRenderer.updateTargetedEntity}; a null target too: the use key runs with it) and the use
 * key with every hand's block click and item use, the items' use on the client world. Faked as
 * in {@link PlaceDump}: the game renderer (allocated), the particle manager (silent). Per case
 * the client world's map id counter starts again at 0 (a fresh client world), the cooldowns are
 * cleared.
 *
 * <p>First one facts line per item: {@code {"type":"item","id","class","use","food","always"}}
 * ({@code use}: the simple name of the class that declares the item's use in the air, Legacy
 * Yarn {@code method_13649}; {@code food}: a {@code FoodItem}; {@code always}: its {@code
 * alwaysEdible}). Then per case the fields of {@code place.jsonl.gz} (its {@code blocks} and
 * {@code changed} over {@code "area"}: every block an item's ray can reach, reset to the
 * scenario's world before each case) plus {@code "food"} (the food level), {@code "inv"} (the
 * other non-empty inventory slots before, {@code [[index, hex]...]}, {@code PlayerInventory}
 * indices), {@code "inv_after"} (every non-empty slot after, the hands included), {@code
 * "using"} ({@code null}, {@code "main"} or {@code "off"}: the hand the client is using after
 * the key), {@code "use_left"} (the use ticks left) and {@code "cooldown"} (the items cooling
 * down after the key, raw ids).
 */
final class AirUseDump {
    private AirUseDump() {}

    static final int CASES = 3000;

    /** The region every case resets and records: {@code x0, y0, z0, x1, y1, z1}. */
    static final int[] AREA = {-7, 60, -6, 7, 71, 8};

    /** The stacks under test (raw item id, damage); the off hand draws from these and the ammunition. */
    static final int[][] HELD = {
        {325, 0}, {325, 0}, {326, 0}, {326, 0}, {327, 0}, {327, 0}, {335, 0}, {333, 0}, {333, 0}, {445, 0},
        {448, 0}, {374, 0}, {374, 0}, {111, 0}, {111, 0}, {381, 0}, {381, 0}, {261, 0}, {261, 0}, {383, 0},
        {401, 0}, {346, 0}, {395, 0}, {395, 0}, {387, 0}, {453, 0}, {368, 0}, {332, 0}, {344, 0}, {384, 0},
        {438, 0}, {441, 0}, {373, 0}, {260, 0}, {322, 0}, {322, 1}, {432, 0}, {364, 0}, {391, 0}, {392, 0},
        {282, 0}, {396, 0}, {367, 0}, {442, 0}, {307, 0}, {443, 0}, {398, 0}, {280, 0}, {1, 0}, {449, 0},
        {420, 0}, {421, 0}, {358, 0}, {329, 0}, {354, 0},
    };

    /** Arrows (and a rocket) for the bow's search. */
    static final int[][] AMMO = {{262, 0}, {262, 0}, {439, 0}, {440, 0}, {401, 0}};

    /** Fluids and what stands among them: raw {@code id << 4 | meta}. */
    static final int[] FLUID = {
        9 << 4, 9 << 4, 9 << 4, 8 << 4, 8 << 4 | 1, 8 << 4 | 4, 8 << 4 | 7, 8 << 4 | 8, 9 << 4 | 3, 11 << 4,
        11 << 4, 10 << 4, 10 << 4 | 2, 10 << 4 | 6, 79 << 4, 174 << 4, 212 << 4, 1 << 4, 44 << 4, 31 << 4 | 1,
        0, 20 << 4, 18 << 4, 78 << 4, 50 << 4 | 5, 120 << 4, 120 << 4 | 4, 111 << 4, 30 << 4, 37 << 4,
        106 << 4 | 1, 107 << 4 | 4, 107 << 4, 171 << 4, 55 << 4, 66 << 4, 90 << 4 | 1, 83 << 4,
    };

    private static GameRenderer renderer;
    private static Method doUse;

    private static int pick(Rng r, int[] a) {
        return a[r.nextInt(a.length)];
    }

    private static int[] pick(Rng r, int[][] a) {
        return a[r.nextInt(a.length)];
    }

    static void cases(long seed, int count, Consumer<String> sink) {
        Scenario sc = new Scenario("air_use").spawn(0.5, 64, 0.5, 0, 0);
        sc.fill(-4, 63, -3, 4, 63, 7, 1, 0);
        Harness.Run run = new Harness.Run(sc);
        MinecraftClient c = MinecraftClient.getInstance();
        if (renderer == null) {
            renderer = Reflect.allocate(GameRenderer.class);
            Reflect.set(GameRenderer.class, renderer, "client", c);
            Reflect.set(GameRenderer.class, renderer, "firstPersonRenderer", Reflect.allocate(HeldItemRenderer.class));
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
                use = item.getClass().getMethod("method_13649", net.minecraft.world.World.class,
                        net.minecraft.entity.player.PlayerEntity.class, Hand.class).getDeclaringClass().getSimpleName();
            } catch (NoSuchMethodException e) {
                throw new IllegalStateException(e);
            }
            boolean food = item instanceof FoodItem;
            boolean always = food && Reflect.getBoolean(FoodItem.class, item, "alwaysEdible");
            sink.accept("{\"type\":\"item\",\"id\":" + Item.getRawId(item) + ",\"class\":\"" + item.getClass().getSimpleName()
                    + "\",\"use\":\"" + use + "\",\"food\":" + food + ",\"always\":" + always + "}");
        }
        for (int i = 0; i < count; i++) {
            sink.accept(one(run, c, new Rng(seed * 1_000_231L + i + 23), i));
        }
        ClientPlayerEntity p = run.player;
        p.input.sneaking = false;
        p.method_13053();
        p.inventory.clear();
        p.getHungerManager().setFoodLevel(20);
        c.interactionManager.setGameMode(GameMode.SURVIVAL);
    }

    private static ItemStack stack(Rng r, int[] spec) {
        Item it = Item.byRawId(spec[0]);
        int n = r.chance(0.5) ? 1 : r.range(1, Math.max(1, it.getMaxCount()));
        ItemStack s = new ItemStack(it, n, spec[1]);
        try {
            if (spec[0] == 383) {
                s.setNbt(StringNbtReader.parse(r.chance(0.5) ? "{EntityTag:{id:\"minecraft:pig\"}}" : "{EntityTag:{id:\"minecraft:cow\"}}"));
            } else if (spec[0] == 453 && r.chance(0.6)) {
                s.setNbt(StringNbtReader.parse("{Recipes:[\"minecraft:stick\"]}"));
            }
        } catch (net.minecraft.nbt.NbtException e) {
            throw new IllegalStateException(e);
        }
        return s;
    }

    private static String one(Harness.Run run, MinecraftClient c, Rng r, int index) {
        ClientPlayerEntity player = run.player;
        player.method_13053();
        player.inventory.clear();
        @SuppressWarnings("unchecked")
        Map<Item, ?> cooldowns = (Map<Item, ?>) Reflect.get(net.minecraft.class_2686.class, player.getItemCooldownManager(), "field_12306");
        cooldowns.clear();
        // a fresh client world's map ids (`TemporaryStateManager`): the first map made is map 0
        @SuppressWarnings("unchecked")
        Map<String, Short> ids = (Map<String, Short>) Reflect.get(net.minecraft.world.PersistentStateManager.class,
                run.world.getPersistentStateManager(), "idCounts");
        ids.clear();
        c.currentScreen = null;
        // everything an item's ray reaches (5 blocks from the eyes) back to the scenario's
        // world: what an earlier case poured or drained there is gone
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int z = AREA[2]; z <= AREA[5]; z++) {
                for (int y = AREA[1]; y <= AREA[4]; y++) {
                    run.world.removeBlockEntity(new BlockPos(x, y, z));
                    boolean floor = y == 63 && x >= -4 && x <= 4 && z >= -3 && z <= 7;
                    run.setRaw(x, y, z, floor ? 1 << 4 : 0);
                }
            }
        }
        for (int x = -4; x <= 4; x++) {
            for (int z = -2; z <= 6; z++) {
                run.setRaw(x, 63, z, r.chance(0.1) ? pick(r, PlaceDump.AROUND) : 1 << 4);
            }
        }
        // the fluids: a pool at y 64 (sometimes y 63 too, in place of the floor) and single cells
        if (r.chance(0.4)) {
            int f = pick(r, FLUID);
            int x0 = r.range(-4, 0), x1 = r.range(0, 4), z0 = r.range(1, 4), z1 = r.range(3, 6);
            for (int x = x0; x <= x1; x++) {
                for (int z = z0; z <= z1; z++) {
                    run.setRaw(x, 64, z, r.chance(0.85) ? f : pick(r, FLUID));
                    if (r.chance(0.3)) {
                        run.setRaw(x, 63, z, pick(r, FLUID));
                    }
                }
            }
        }
        for (int k = r.nextInt(14); k > 0; k--) {
            int x = r.range(-4, 4), y = r.range(63, 67), z = r.range(-2, 6);
            run.setRaw(x, y, z, pick(r, FLUID));
        }
        double m = r.nextDouble();
        GameMode mode = m < 0.5 ? GameMode.SURVIVAL : m < 0.75 ? GameMode.CREATIVE : m < 0.9 ? GameMode.ADVENTURE : GameMode.SPECTATOR;
        c.interactionManager.setGameMode(mode);
        boolean sneaking = r.chance(0.2);
        player.input.sneaking = sneaking;
        int food = r.chance(0.5) ? 20 : r.nextInt(21);
        player.getHungerManager().setFoodLevel(food);
        ItemStack held = r.chance(0.95) ? stack(r, pick(r, HELD)) : ItemStack.EMPTY;
        player.inventory.selectedSlot = r.nextInt(9);
        player.inventory.field_15082.set(player.inventory.selectedSlot, held);
        ItemStack off = ItemStack.EMPTY;
        if (r.chance(0.35)) {
            off = stack(r, r.chance(0.25) ? pick(r, AMMO) : pick(r, HELD));
        }
        player.inventory.field_15084.set(0, off);
        if (r.chance(0.4)) {
            int k = r.nextInt(36);
            if (k != player.inventory.selectedSlot) {
                player.inventory.field_15082.set(k, stack(r, pick(r, AMMO)));
            }
        }
        if (r.chance(0.1)) {
            int k = r.nextInt(36);
            if (k != player.inventory.selectedSlot) {
                player.inventory.field_15082.set(k, stack(r, r.chance(0.5) ? new int[] {326, 0} : new int[] {373, 0}));
            }
        }
        if (r.chance(0.08)) {
            // a full inventory (what a filled bucket or bottle does not fit into is dropped)
            for (int k = 0; k < 36; k++) {
                if (k != player.inventory.selectedSlot && player.inventory.field_15082.get(k).isEmpty()) {
                    player.inventory.field_15082.set(k, new ItemStack(Item.byRawId(4), 64));
                }
            }
        }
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
        float yaw = r.chance(0.75) ? (float) ((r.nextDouble() - 0.5) * 140.0) : (float) ((r.nextDouble() - 0.5) * 360.0);
        float pitch = r.chance(0.7) ? (float) (r.nextDouble() * 75.0) : (float) ((r.nextDouble() - 0.5) * 180.0);
        player.yaw = yaw;
        player.pitch = pitch;
        player.prevYaw = yaw;
        player.prevPitch = pitch;
        player.headYaw = yaw;

        StringBuilder b = new StringBuilder(4096);
        b.append("{\"case\":").append(index).append(",\"mode\":\"").append(mode.getGameModeName()).append("\",\"sneaking\":").append(sneaking);
        b.append(",\"pos\":[").append(f64(px)).append(',').append(f64(py)).append(',').append(f64(pz)).append(']');
        b.append(",\"yaw\":").append(f32(yaw)).append(",\"pitch\":").append(f32(pitch));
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
        c.gameRenderer = renderer;
        c.particleManager = SilentParticleManager.get();
        CapturingNetworkHandler net = run.net;
        try {
            // as PlaceDump: the last tick's move queried the blocks around the player's box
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
            // (a null target too: the use key warns and uses the items)
            doUse.invoke(c);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("case " + index, e);
        } finally {
            c.gameRenderer = (GameRenderer) was;
            c.particleManager = particles;
        }
        b.append(",\"packets\":[");
        for (int k = 0; k < net.sent.size(); k++) {
            Packet<?> p = net.sent.get(k);
            b.append(k > 0 ? "," : "").append('"');
            if (p instanceof PlayerInteractBlockC2SPacket q) {
                b.append('p').append(body(q));
            } else {
                b.append("o:").append(p.getClass().getSimpleName()).append(':').append(body(p));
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
        b.append(",\"held_after\":\"").append(ClickDump.hex(held)).append('"');
        b.append(",\"slot_after\":\"").append(ClickDump.hex(player.inventory.field_15082.get(player.inventory.selectedSlot))).append('"');
        b.append(",\"offhand_after\":\"").append(ClickDump.hex(player.inventory.field_15084.get(0))).append('"');
        b.append(",\"inv_after\":").append(inventory(player, false));
        b.append(",\"using\":");
        if (player.method_13061()) {
            b.append(player.method_13062() == Hand.OFF_HAND ? "\"off\"" : "\"main\"");
        } else {
            b.append("null");
        }
        b.append(",\"use_left\":").append(player.method_13065());
        b.append(",\"cooldown\":[");
        first = true;
        for (Item it : cooldowns.keySet()) {
            b.append(first ? "" : ",").append(Item.getRawId(it));
            first = false;
        }
        b.append("],\"screen\":").append(c.currentScreen == null ? "null" : "\"" + c.currentScreen.getClass().getSimpleName() + "\"");
        b.append('}');
        player.method_13053();
        c.currentScreen = null;
        return b.toString();
    }

    /** Every position of the area with its raw state. */
    private static int[][] area(Harness.Run run) {
        int[][] out = new int[(AREA[3] - AREA[0] + 1) * (AREA[4] - AREA[1] + 1) * (AREA[5] - AREA[2] + 1)][];
        int k = 0;
        for (int x = AREA[0]; x <= AREA[3]; x++) {
            for (int y = AREA[1]; y <= AREA[4]; y++) {
                for (int z = AREA[2]; z <= AREA[5]; z++) {
                    net.minecraft.block.BlockState s = run.world.getBlockState(new BlockPos(x, y, z));
                    int raw = net.minecraft.block.Block.getIdByBlock(s.getBlock()) << 4 | s.getBlock().getData(s);
                    out[k++] = new int[] {x, y, z, raw};
                }
            }
        }
        return out;
    }

    /** The non-empty slots ({@code PlayerInventory} indices); {@code others}: without the hands. */
    private static String inventory(ClientPlayerEntity p, boolean others) {
        StringBuilder s = new StringBuilder("[");
        boolean first = true;
        for (int k = 0; k < p.inventory.getInvSize(); k++) {
            if (others && (k == p.inventory.selectedSlot || k == 40)) {
                continue;
            }
            ItemStack st = p.inventory.getInvStack(k);
            if (!st.isEmpty()) {
                s.append(first ? "" : ",").append('[').append(k).append(",\"").append(ClickDump.hex(st)).append("\"]");
                first = false;
            }
        }
        return s.append(']').toString();
    }

    private static String body(Packet<?> p) {
        PacketByteBuf buf = new PacketByteBuf(Unpooled.buffer());
        try {
            p.write(buf);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
        StringBuilder s = new StringBuilder();
        while (buf.isReadable()) {
            int v = buf.readUnsignedByte();
            s.append(Character.forDigit(v >> 4, 16)).append(Character.forDigit(v & 15, 16));
        }
        return s.toString();
    }

    private static String f64(double d) {
        return "[" + d + ",\"" + Long.toHexString(Double.doubleToRawLongBits(d)) + "\"]";
    }

    private static String f32(float f) {
        return "[" + f + ",\"" + Integer.toHexString(Float.floatToRawIntBits(f)) + "\"]";
    }
}
