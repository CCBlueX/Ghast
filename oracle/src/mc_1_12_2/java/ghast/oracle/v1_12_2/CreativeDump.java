package ghast.oracle.v1_12_2;

import ghast.oracle.Rng;
import ghast.oracle.Scenario;
import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.CreativeInventoryListener;
import net.minecraft.client.gui.screen.ingame.CreativeInventoryScreen;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.screen.ingame.HandledScreen;
import net.minecraft.client.gui.screen.ingame.SurvivalInventoryScreen;
import net.minecraft.entity.player.ClientPlayerEntity;
import net.minecraft.class_3251;
import net.minecraft.entity.player.PlayerInventory;
import net.minecraft.inventory.SimpleInventory;
import net.minecraft.inventory.slot.Slot;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.item.itemgroup.ItemGroup;
import net.minecraft.network.Packet;
import net.minecraft.network.packet.c2s.play.ClickWindowC2SPacket;
import net.minecraft.network.packet.c2s.play.GuiCloseC2SPacket;
import net.minecraft.network.packet.c2s.play.CreativeInventoryActionC2SPacket;
import net.minecraft.network.packet.s2c.play.ScreenHandlerSlotUpdateS2CPacket;
import net.minecraft.screen.ChestScreenHandler;
import net.minecraft.screen.ScreenHandler;
import net.minecraft.util.ItemAction;
import net.minecraft.util.PacketByteBuf;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.reflect.Method;
import java.util.List;
import java.util.function.Consumer;

/**
 * 1.12.2 creative mode inventory through the real client: {@code clicks_creative_seed1.jsonl.gz}.
 *
 * <p>Three case kinds, chosen per case:
 * <ul>
 * <li>{@code "screen"}: window 0 opened in creative mode is the {@code CreativeInventoryScreen}. Real:
 * the screen's constructor ({@code CreativeScreenHandler}, made the player's open handler), its tab
 * switch ({@code setSelectedTab}: the inventory tab's slot wrappers and delete slot, the item tabs'
 * real item lists and {@code scrollItems}), the {@code CreativeInventoryListener} added to the
 * player's {@code PlayerScreenHandler} as {@code init} adds it (one {@code sendContentUpdates}
 * against the handler's tracked stacks), {@code onMouseClick} with the slot / button / action a
 * {@code HandledScreen} passes, {@code ClientPlayNetworkHandler.onScreenHandlerSlotUpdate} for server
 * slot packets while the screen is open, and {@code ClientPlayerInteractionManager}'s creative
 * packets. The tracked stacks start empty, equal to the slots or half known (earlier broadcasts);
 * never for the crafting grid and result (the survival screen's {@code removed()} clears them before
 * each broadcast, so only server slot packets while the screen is open could leave them tracked).
 * Faked: the rest of {@code init} (buttons, search field, sizes: nothing the click code reads), the
 * screen is put into {@code MinecraftClient.currentScreen} directly; the search tab is not used
 * (its list needs the search field). The saved toolbars ({@code class_3251}) are the real class
 * over a scratch directory, filled at random per case.</li>
 * <li>{@code "pick"}: the pick block key in creative mode, no screen open: the tail of
 * {@code MinecraftClient.doPick} ({@code PlayerInventory.addPickBlock} and the creative packet of the
 * selected slot) with a random item / data / has-data triple. Faked: the triple, which
 * {@code doPick} would resolve from the targeted block or entity.</li>
 * <li>{@code "window"}: a chest opened in creative mode: plain {@code clickSlot} clicks (window
 * clicks, the middle-click clone included) as in {@code ClickDump}.</li>
 * </ul>
 *
 * <p>Line: {@code {"case","kind","selected","tab","last":[45 hex]|null} + state +
 * {"open":[packets],"events":[...]}}; events {@code {"click":[slot,button,action],"menu":hex|null}},
 * {@code {"tab":index}}, {@code {"server_slot":[window,slot],"item":hex}}, {@code {"pick":[item,data,
 * has_data]}}, each followed by {@code "packets"} and the state after. State: {@code "w0"} (45 window 0
 * slots), {@code "screen"} (the chest's slots, window cases), {@code "cursor"}, {@code "selected"}.
 * Packets: {@code "c"} + creative action body, {@code "w"} + window click body, {@code "o:"} + class.
 */
final class CreativeDump {
    private CreativeDump() {}

    static final int CASES = 2000;
    private static final int INVENTORY_TAB = 11;
    private static final int SEARCH_TAB = 5;
    private static final int HOTBAR_TAB = 4;
    private static final int[] ARMOR = {298, 307, 310, 317, 86, 397, 443};

    static void cases(long seed, int count, Consumer<String> sink) {
        Harness.Run run = newRun();
        for (int i = 0; i < count; i++) {
            sink.accept(one(run, new Rng(seed * 1_000_211L + i + 3), i));
        }
        MinecraftClient.getInstance().currentScreen = null;
    }

    static Harness.Run newRun() {
        return new Harness.Run(new Scenario("creative").mode(Scenario.GameMode.CREATIVE)
                .fill(-8, 63, -8, 8, 63, 8, 1).spawn(0.5, 64, 0.5, 0, 0));
    }

    private static String one(Harness.Run run, Rng r, int index) {
        MinecraftClient client = MinecraftClient.getInstance();
        ClientPlayerEntity player = run.player;
        PlayerInventory inv = player.inventory;
        ScreenHandler w0 = player.playerScreenHandler;
        client.currentScreen = null;
        player.openScreenHandler = w0;
        inv.setCursorStack(ItemStack.EMPTY);
        // A fresh player screen handler each case (its tracked stacks are the case's "last").
        w0 = newPlayerHandler(player);
        double fill = 0.1 + r.nextDouble() * 0.7;
        for (int k = 0; k < 36; k++) {
            inv.field_15082.set(k, r.chance(fill) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
        }
        for (int k = 0; k < 4; k++) {
            inv.field_15083.set(k, r.chance(0.3) ? ClickDump.stack(r, ARMOR) : ItemStack.EMPTY);
        }
        inv.field_15084.set(0, r.chance(0.3) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
        // the crafting grid stays empty: the creative screen hides it and clears it when it opens
        inv.selectedSlot = r.nextInt(9);
        // the saved toolbars (the hotbar tab shows them, the load key reads them)
        for (int t = 0; t < 9; t++) {
            boolean empty = r.chance(0.5);
            java.util.List<ItemStack> saved = storage(client).method_14450(t);
            for (int k = 0; k < 9; k++) {
                saved.set(k, !empty && r.chance(0.6) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
            }
        }
        double q = r.nextDouble();
        String kind = q < 0.75 ? "screen" : q < 0.88 ? "pick" : "window";
        CapturingNetworkHandler net = run.net;
        net.sent.clear();

        StringBuilder b = new StringBuilder(8192);
        b.append("{\"case\":").append(index).append(",\"kind\":\"").append(kind).append('"');
        ScreenHandler h = w0;
        CreativeInventoryScreen screen = null;
        int tab = -1;
        switch (kind) {
            case "screen" -> {
                // the handler's tracked stacks: what the last broadcast saw
                @SuppressWarnings("unchecked")
                List<ItemStack> tracked = (List<ItemStack>) Reflect.get(ScreenHandler.class, w0, "field_15099");
                double known = r.nextDouble();
                for (int k = 0; k < tracked.size(); k++) {
                    ItemStack cur = w0.getSlot(k).getStack();
                    // the crafting grid and result are cleared whenever the creative screen opens
                    boolean grid = k < 5;
                    tracked.set(k, grid || known < 0.3 ? ItemStack.EMPTY : known < 0.6 ? cur.copy() : r.chance(0.5) ? cur.copy() : ItemStack.EMPTY);
                }
                b.append(",\"selected\":").append(inv.selectedSlot);
                tab = r.chance(0.5) ? INVENTORY_TAB : pickItemTab(r);
                b.append(",\"tab\":").append(tab).append(",\"last\":[");
                for (int k = 0; k < tracked.size(); k++) {
                    b.append(k > 0 ? "," : "").append('"').append(ClickDump.hex(tracked.get(k))).append('"');
                }
                b.append(']');
                state(b, player, w0, null);
                screen = open(client, player, tab);
                h = player.openScreenHandler;
            }
            case "pick" -> {
                b.append(",\"selected\":").append(inv.selectedSlot).append(",\"tab\":-1,\"last\":null");
                state(b, player, w0, null);
            }
            default -> {
                h = new ChestScreenHandler(inv, new SimpleInventory("c", false, 27), player);
                h.syncId = r.range(1, 100);
                b.append(",\"selected\":").append(inv.selectedSlot).append(",\"tab\":-1,\"last\":null,\"sync\":").append(h.syncId);
                for (int k = 0; k < 27; k++) {
                    h.getSlot(k).setStack(r.chance(fill) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
                }
                player.openScreenHandler = h;
                if (r.chance(0.3)) {
                    inv.setCursorStack(ClickDump.stack(r, ClickDump.ITEMS));
                }
                state(b, player, w0, h);
            }
        }
        b.append(",\"open\":");
        packets(b, net);
        b.append(",\"events\":[");
        int events = r.range(1, 10);
        for (int e = 0; e < events; e++) {
            if (e > 0) {
                b.append(',');
            }
            net.sent.clear();
            b.append('{');
            switch (kind) {
                case "screen" -> {
                    double p = r.nextDouble();
                    if (p < 0.04) {
                        // escape, then the inventory key again (the tab is kept)
                        b.append("\"reopen\":true");
                        close(client, player, screen);
                        screen = open(client, player, tab);
                    } else if (p < 0.12) {
                        tab = r.chance(0.5) ? INVENTORY_TAB : pickItemTab(r);
                        b.append("\"tab\":").append(tab);
                        call(CreativeInventoryScreen.class, screen, "setSelectedTab", ItemGroup.itemGroups[tab]);
                        if (tab != INVENTORY_TAB) {
                            scroll(r, screen);
                        }
                    } else if (p < 0.2) {
                        serverSlot(b, r, client, player);
                    } else {
                        screenClick(b, r, screen, player, tab);
                    }
                }
                case "pick" -> pick(b, r, client, player);
                default -> windowClick(b, r, client, player, h);
            }
            b.append(",\"packets\":");
            packets(b, net);
            state(b, player, w0, kind.equals("window") ? h : null);
            b.append('}');
        }
        b.append("]}");
        if (screen != null) {
            close(client, player, screen);
        }
        client.currentScreen = null;
        player.openScreenHandler = player.playerScreenHandler;
        inv.setCursorStack(ItemStack.EMPTY);
        return b.toString();
    }

    /** A new {@code PlayerScreenHandler} for the player, as a respawn makes one. */
    private static ScreenHandler newPlayerHandler(ClientPlayerEntity player) {
        ScreenHandler h = new net.minecraft.screen.PlayerScreenHandler(player.inventory, !player.world.isClient, player);
        player.playerScreenHandler = h;
        player.openScreenHandler = h;
        return h;
    }

    private static int pickItemTab(Rng r) {
        int t;
        do {
            t = r.nextInt(11);
        } while (t == SEARCH_TAB);
        return t;
    }

    /**
     * The inventory key in creative mode ({@code MinecraftClient.handleInputEvents}): the survival
     * screen whose {@code init} replaces itself with the creative screen
     * ({@code setScreen} runs the survival screen's {@code removed()} first: the player handler's
     * {@code close}), then the creative screen's {@code init} without its widgets: the last tab
     * restored, the listener added.
     */
    private static CreativeInventoryScreen open(MinecraftClient client, ClientPlayerEntity player, int tab) {
        SurvivalInventoryScreen survival = new SurvivalInventoryScreen(player);
        Reflect.set(Screen.class, survival, "client", client);
        client.currentScreen = survival;
        // SurvivalInventoryScreen.removed(): its recipe book's key repeat switch (LWJGL), then
        // HandledScreen.removed()
        survival.screenHandler.close(player);
        CreativeInventoryScreen screen = new CreativeInventoryScreen(player);
        Reflect.set(Screen.class, screen, "client", client);
        client.currentScreen = screen;
        player.openScreenHandler = screen.screenHandler;
        Reflect.set(CreativeInventoryScreen.class, null, "selectedTab", -1);
        call(CreativeInventoryScreen.class, screen, "setSelectedTab", ItemGroup.itemGroups[tab]);
        CreativeInventoryListener listener = new CreativeInventoryListener(client);
        Reflect.set(CreativeInventoryScreen.class, screen, "listener", listener);
        player.playerScreenHandler.addListener(listener);
        return screen;
    }

    /**
     * Escape: {@code ClientPlayerEntity.closeHandledScreen} (the close packet, the cursor cleared,
     * the player's handler open again) and {@code setScreen(null)}'s call of the screen's
     * {@code removed()} (the creative handler's {@code close}, the listener removed).
     */
    private static void close(MinecraftClient client, ClientPlayerEntity player, CreativeInventoryScreen screen) {
        client.getNetworkHandler().sendPacket(new GuiCloseC2SPacket(player.openScreenHandler.syncId));
        player.inventory.setCursorStack(ItemStack.EMPTY);
        player.openScreenHandler = player.playerScreenHandler;
        screen.screenHandler.close(player);
        player.playerScreenHandler.removeListener((CreativeInventoryListener) Reflect.get(CreativeInventoryScreen.class, screen, "listener"));
        client.currentScreen = null;
    }

    private static void scroll(Rng r, CreativeInventoryScreen screen) {
        ScreenHandler h = screen.screenHandler;
        float pos = r.chance(0.3) ? 0.0F : r.nextInt(101) / 100.0F;
        call(h.getClass(), h, "scrollItems", pos);
    }

    private static void screenClick(StringBuilder b, Rng r, CreativeInventoryScreen screen, ClientPlayerEntity player, int tab) {
        ScreenHandler h = screen.screenHandler;
        List<Slot> slots = h.slots;
        boolean items = tab != INVENTORY_TAB;
        if (items && r.chance(0.3)) {
            scroll(r, screen);
        }
        int n = slots.size();
        int index;
        if (r.chance(0.07)) {
            index = -999;
        } else if (items && r.chance(0.5)) {
            index = 45 + r.nextInt(9); // the hotbar row
        } else if (!items && r.chance(0.05)) {
            index = n - 1; // the delete slot
        } else if (!items) {
            index = 5 + r.nextInt(n - 6); // the crafting grid (0..4) is not on the screen
        } else {
            index = r.nextInt(n);
        }
        int mode = r.pick(new int[] {0, 0, 0, 1, 1, 2, 3, 4, 4, 6});
        int button = r.nextInt(2);
        switch (mode) {
            case 2 -> button = r.nextInt(9);
            case 3 -> button = 2;
            case 6 -> button = 0;
            default -> {}
        }
        if (index == -999 && (mode == 2 || mode == 3 || mode == 6)) {
            mode = r.chance(0.5) ? 0 : 4;
            button = r.nextInt(2);
        }
        if (r.chance(0.25) && player.inventory.getCursorStack().isEmpty() && items) {
            // a stack picked from the menu first, as most item tab clicks start
            index = r.nextInt(45);
            mode = 0;
            button = r.nextInt(2);
        }
        Slot slot = index < 0 ? null : slots.get(index);
        b.append("\"click\":[").append(index).append(',').append(button).append(',').append(mode).append(']');
        b.append(",\"menu\":");
        if (items && slot != null && index < 45) {
            b.append('"').append(ClickDump.hex(slot.getStack())).append('"');
        } else {
            b.append("null");
        }
        call(HandledScreen.class, screen, "method_1131", slot, slot == null ? -999 : slot.id, button, ItemAction.values()[mode]);
    }

    private static void serverSlot(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        int window = r.chance(0.85) ? 0 : -1;
        int slot = window == -1 ? -1 : r.nextInt(46);
        ItemStack s = r.chance(0.3) ? ItemStack.EMPTY : ClickDump.stack(r, ClickDump.ITEMS);
        b.append("\"server_slot\":[").append(window).append(',').append(slot).append("],\"item\":\"").append(ClickDump.hex(s)).append('"');
        // handled on the client thread, as the network thread hands it over
        Object thread = Reflect.get(MinecraftClient.class, client, "currentThread");
        Reflect.set(MinecraftClient.class, client, "currentThread", Thread.currentThread());
        try {
            client.getNetworkHandler().onScreenHandlerSlotUpdate(new ScreenHandlerSlotUpdateS2CPacket(window, slot, s));
        } finally {
            Reflect.set(MinecraftClient.class, client, "currentThread", thread);
        }
    }

    private static void pick(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        PlayerInventory inv = player.inventory;
        if (r.chance(0.25)) {
            loadHotbar(b, r, client, player);
            return;
        }
        // a stack the inventory holds (selects or swaps it), a variant of it, or another one
        ItemStack held = inv.field_15082.get(r.nextInt(36));
        ItemStack pick;
        if (!held.isEmpty() && r.chance(0.6)) {
            pick = held.copy();
            pick.setCount(1);
            if (r.chance(0.2)) {
                pick.setDamage(r.nextInt(3));
            }
        } else {
            pick = ClickDump.stack(r, ClickDump.ITEMS);
            pick.setCount(1);
        }
        if (r.chance(0.1)) {
            inv.selectedSlot = r.nextInt(9);
        }
        b.append("\"pick\":\"").append(ClickDump.hex(pick)).append("\",\"selected\":").append(inv.selectedSlot);
        // the tail of MinecraftClient.doPick in creative mode (no block entity: ctrl not held)
        inv.method_13250(pick);
        client.interactionManager.clickCreativeStack(player.getStackInHand(net.minecraft.util.Hand.MAIN_HAND), 36 + inv.selectedSlot);
    }

    /** A saved toolbar loaded with its key (hotbar key + load key, no screen open): the real {@code method_14550}. */
    private static void loadHotbar(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        int i = r.nextInt(9);
        java.util.List<ItemStack> saved = storage(client).method_14450(i);
        b.append("\"load_hotbar\":[");
        for (int k = 0; k < 9; k++) {
            ItemStack s = r.chance(0.5) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY;
            saved.set(k, s);
            b.append(k > 0 ? "," : "").append('"').append(ClickDump.hex(s)).append('"');
        }
        b.append(']');
        CreativeInventoryScreen.method_14550(client, i, true, false);
    }

    /** The client's saved toolbars ({@code hotbar.nbt} in a scratch directory: never read or written here). */
    private static class_3251 storage(MinecraftClient client) {
        if (client.field_15872 == null) {
            try {
                client.field_15872 = new class_3251(client, java.nio.file.Files.createTempDirectory("ghast-hotbar").toFile());
            } catch (java.io.IOException e) {
                throw new UncheckedIOException(e);
            }
        }
        return client.field_15872;
    }

    private static void windowClick(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player, ScreenHandler h) {
        int len = h.slots.size();
        int mode = r.pick(new int[] {0, 0, 1, 2, 3, 3, 4, 6});
        int slot = r.nextInt(len);
        int button = r.nextInt(2);
        switch (mode) {
            case 0, 4 -> {
                if (r.chance(0.08)) {
                    slot = -999;
                }
            }
            case 2 -> button = r.nextInt(9);
            case 3 -> button = 2;
            case 6 -> button = 0;
            default -> {}
        }
        b.append("\"click\":[").append(slot).append(',').append(button).append(',').append(mode).append("],\"menu\":null");
        client.interactionManager.method_1224(h.syncId, slot, button, ItemAction.values()[mode], player);
    }

    private static void state(StringBuilder b, ClientPlayerEntity player, ScreenHandler w0, ScreenHandler h) {
        b.append(",\"w0\":[");
        for (int k = 0; k < w0.slots.size(); k++) {
            b.append(k > 0 ? "," : "").append('"').append(ClickDump.hex(w0.getSlot(k).getStack())).append('"');
        }
        b.append("],\"screen\":");
        if (h == null) {
            b.append("null");
        } else {
            b.append('[');
            for (int k = 0; k < h.slots.size() - 36; k++) {
                b.append(k > 0 ? "," : "").append('"').append(ClickDump.hex(h.getSlot(k).getStack())).append('"');
            }
            b.append(']');
        }
        b.append(",\"cursor\":\"").append(ClickDump.hex(player.inventory.getCursorStack())).append("\",\"sel\":").append(player.inventory.selectedSlot);
    }

    private static void packets(StringBuilder b, CapturingNetworkHandler net) {
        b.append('[');
        for (int k = 0; k < net.sent.size(); k++) {
            Packet<?> p = net.sent.get(k);
            b.append(k > 0 ? "," : "").append('"');
            if (p instanceof CreativeInventoryActionC2SPacket c) {
                b.append('c').append(body(c));
            } else if (p instanceof ClickWindowC2SPacket w) {
                b.append('w').append(body(w));
            } else {
                b.append("o:").append(p.getClass().getSimpleName());
            }
            b.append('"');
        }
        b.append(']');
        net.sent.clear();
    }

    private static String body(Packet<?> p) {
        PacketByteBuf buf = new PacketByteBuf(Unpooled.buffer());
        try {
            p.write(buf);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
        StringBuilder s = new StringBuilder();
        ByteBuf bb = buf;
        while (bb.isReadable()) {
            int v = bb.readUnsignedByte();
            s.append(Character.forDigit(v >> 4, 16)).append(Character.forDigit(v & 15, 16));
        }
        return s.toString();
    }

    /** Calls the declared method {@code name} of {@code owner} with {@code args.length} parameters. */
    static Object call(Class<?> owner, Object target, String name, Object... args) {
        for (Method m : owner.getDeclaredMethods()) {
            if (m.getName().equals(name) && m.getParameterCount() == args.length) {
                try {
                    m.setAccessible(true);
                    return m.invoke(target, args);
                } catch (ReflectiveOperationException e) {
                    throw new IllegalStateException(name, e);
                }
            }
        }
        throw new IllegalStateException("no method " + owner.getName() + "#" + name);
    }
}
