package ghast.oracle.v1_16_5;

import ghast.oracle.Rng;
import ghast.oracle.Scenario;
import io.netty.buffer.ByteBuf;
import io.netty.buffer.Unpooled;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.screen.ingame.CreativeInventoryListener;
import net.minecraft.client.gui.screen.ingame.CreativeInventoryScreen;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.screen.ingame.HandledScreen;
import net.minecraft.client.gui.screen.ingame.InventoryScreen;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.client.option.HotbarStorage;
import net.minecraft.client.network.ClientPlayerEntity;
import net.minecraft.entity.player.PlayerInventory;
import net.minecraft.screen.slot.Slot;
import net.minecraft.item.ItemStack;
import net.minecraft.item.ItemGroup;
import net.minecraft.network.Packet;
import net.minecraft.network.packet.c2s.play.ClickSlotC2SPacket;
import net.minecraft.network.packet.c2s.play.CloseHandledScreenC2SPacket;
import net.minecraft.network.packet.c2s.play.CreativeInventoryActionC2SPacket;
import net.minecraft.network.packet.s2c.play.ScreenHandlerSlotUpdateS2CPacket;
import net.minecraft.screen.GenericContainerScreenHandler;
import net.minecraft.screen.ScreenHandler;
import net.minecraft.screen.ScreenHandlerType;
import net.minecraft.world.GameMode;
import net.minecraft.network.PacketByteBuf;
import net.minecraft.screen.slot.SlotActionType;
import net.minecraft.text.LiteralText;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.reflect.Method;
import java.util.List;
import java.util.function.Consumer;

/**
 * 1.16.5 creative mode inventory through the real client: {@code clicks_creative_seed1.jsonl.gz}.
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
 * over a scratch directory, filled at random per case; the hotbar tab is not used (its placeholder
 * stacks name the key bindings, which the harness's options do not have).</li>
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
    private static final String[] ARMOR = ClickDump.ARMOR;

    static void cases(long seed, int count, Consumer<String> sink) {
        Harness.Run run = newRun();
        for (int i = 0; i < count; i++) {
            sink.accept(one(run, new Rng(seed * 1_000_211L + i + 3), i));
        }
        Harness.client.currentScreen = null;
    }

    static Harness.Run newRun() {
        return new Harness.Run(new Scenario("creative").mode(Scenario.GameMode.CREATIVE)
                .fill(-8, 63, -8, 8, 63, 8, States.id("stone"), 0).spawn(0.5, 64, 0.5, 0, 0));
    }

    private static String one(Harness.Run run, Rng r, int index) {
        MinecraftClient client = Harness.client;
        ClientPlayerEntity player = run.player;
        PlayerInventory inv = player.inventory;
        ScreenHandler w0 = player.playerScreenHandler;
        client.currentScreen = null;
        player.currentScreenHandler = w0;
        inv.setCursorStack(ItemStack.EMPTY);
        // A fresh player screen handler each case (its tracked stacks are the case's "last").
        w0 = newPlayerHandler(player);
        double fill = 0.1 + r.nextDouble() * 0.7;
        for (int k = 0; k < 36; k++) {
            inv.main.set(k, r.chance(fill) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
        }
        for (int k = 0; k < 4; k++) {
            inv.armor.set(k, r.chance(0.3) ? ClickDump.stack(r, ARMOR) : ItemStack.EMPTY);
        }
        inv.offHand.set(0, r.chance(0.3) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
        // the crafting grid stays empty: the creative screen hides it and clears it when it opens
        inv.selectedSlot = r.nextInt(9);
        // the saved toolbars (the hotbar tab shows them, the load key reads them)
        for (int t = 0; t < 9; t++) {
            boolean empty = r.chance(0.5);
            java.util.List<ItemStack> saved = storage(client).getSavedHotbar(t);
            for (int k = 0; k < 9; k++) {
                saved.set(k, !empty && r.chance(0.6) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
            }
        }
        double q = r.nextDouble();
        String kind = q < 0.7 ? "screen" : q < 0.82 ? "pick" : q < 0.92 ? "window" : "open_window";
        if (kind.equals("open_window")) {
            return openWindowCase(r, index, client, player, w0);
        }
        CapturingConnection net = Harness.connection;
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
                List<ItemStack> tracked = (List<ItemStack>) Reflect.get(ScreenHandler.class, w0, "trackedStacks");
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
                h = player.currentScreenHandler;
            }
            case "pick" -> {
                b.append(",\"selected\":").append(inv.selectedSlot).append(",\"tab\":-1,\"last\":null");
                state(b, player, w0, null);
            }
            default -> {
                h = GenericContainerScreenHandler.createGeneric9x3(r.range(1, 100), inv);
                b.append(",\"selected\":").append(inv.selectedSlot).append(",\"tab\":-1,\"last\":null,\"sync\":").append(h.syncId);
                for (int k = 0; k < 27; k++) {
                    h.getSlot(k).setStack(r.chance(fill) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY);
                }
                player.currentScreenHandler = h;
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
                        call(CreativeInventoryScreen.class, screen, "setSelectedTab", ItemGroup.GROUPS[tab]);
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
        player.currentScreenHandler = player.playerScreenHandler;
        inv.setCursorStack(ItemStack.EMPTY);
        return b.toString();
    }

    /**
     * A server window opened over window 0's screen while a stack is carried: the real
     * {@code HandledScreens.open} order (the new handler made current, then {@code openScreen}
     * removes the old screen: survival {@code InventoryScreen.removed()} for real, the creative
     * screen's as in {@link #close} without the packet), the new screen itself is not built.
     */
    private static String openWindowCase(Rng r, int index, MinecraftClient client, ClientPlayerEntity player, ScreenHandler w0) {
        PlayerInventory inv = player.inventory;
        CapturingConnection net = Harness.connection;
        boolean survival = r.chance(0.5);
        if (survival) {
            client.interactionManager.setGameMode(GameMode.SURVIVAL);
        }
        int tab = survival ? -1 : r.chance(0.5) ? INVENTORY_TAB : pickItemTab(r);
        StringBuilder b = new StringBuilder(4096);
        b.append("{\"case\":").append(index).append(",\"kind\":\"open_window\",\"survival\":").append(survival)
                .append(",\"selected\":").append(inv.selectedSlot).append(",\"tab\":").append(tab).append(",\"last\":null");
        state(b, player, w0, null);
        net.sent.clear();
        CreativeInventoryScreen screen = null;
        if (survival) {
            InventoryScreen s = new InventoryScreen(player);
            Reflect.set(Screen.class, s, "client", client);
            client.currentScreen = s;
            player.currentScreenHandler = player.playerScreenHandler;
        } else {
            screen = open(client, player, tab);
        }
        ItemStack carried = r.chance(0.75) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY;
        inv.setCursorStack(carried);
        b.append(",\"carried\":\"").append(ClickDump.hex(carried)).append("\",\"open\":");
        packets(b, net);
        int sync = r.range(1, 100);
        b.append(",\"events\":[{\"open_window\":").append(sync);
        ScreenHandler h = ScreenHandlerType.GENERIC_9X3.create(sync, inv);
        player.currentScreenHandler = h;
        if (survival) {
            client.currentScreen.removed();
        } else {
            screen.getScreenHandler().close(player);
            player.playerScreenHandler.removeListener((CreativeInventoryListener) Reflect.get(CreativeInventoryScreen.class, screen, "listener"));
        }
        client.currentScreen = null;
        b.append(",\"packets\":");
        packets(b, net);
        state(b, player, w0, null);
        b.append("}]}");
        player.currentScreenHandler = player.playerScreenHandler;
        inv.setCursorStack(ItemStack.EMPTY);
        if (survival) {
            client.interactionManager.setGameMode(GameMode.CREATIVE);
        }
        return b.toString();
    }

    /** A new {@code PlayerScreenHandler} for the player, as a respawn makes one. */
    private static ScreenHandler newPlayerHandler(ClientPlayerEntity player) {
        ScreenHandler h = new net.minecraft.screen.PlayerScreenHandler(player.inventory, !player.world.isClient, player);
        // a final field: a respawn makes a new player entity instead
        Reflect.set(net.minecraft.entity.player.PlayerEntity.class, player, "playerScreenHandler", h);
        player.currentScreenHandler = h;
        return h;
    }

    private static int pickItemTab(Rng r) {
        int t;
        do {
            t = r.nextInt(11);
        } while (t == SEARCH_TAB || t == HOTBAR_TAB);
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
        InventoryScreen survival = new InventoryScreen(player);
        Reflect.set(Screen.class, survival, "client", client);
        client.currentScreen = survival;
        // its init never opened the recipe book, so removed() is HandledScreen's: the handler's close
        survival.removed();
        CreativeInventoryScreen screen = new CreativeInventoryScreen(player);
        Reflect.set(Screen.class, screen, "client", client);
        client.currentScreen = screen;
        player.currentScreenHandler = screen.getScreenHandler();
        // the search box the tab switch reads (never drawn: no text renderer)
        Reflect.set(CreativeInventoryScreen.class, screen, "searchBox",
                new TextFieldWidget(null, 0, 0, 80, 9, new LiteralText("")));
        Reflect.set(CreativeInventoryScreen.class, null, "selectedTab", -1);
        call(CreativeInventoryScreen.class, screen, "setSelectedTab", ItemGroup.GROUPS[tab]);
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
        client.getNetworkHandler().sendPacket(new CloseHandledScreenC2SPacket(player.currentScreenHandler.syncId));
        player.inventory.setCursorStack(ItemStack.EMPTY);
        player.currentScreenHandler = player.playerScreenHandler;
        screen.getScreenHandler().close(player);
        player.playerScreenHandler.removeListener((CreativeInventoryListener) Reflect.get(CreativeInventoryScreen.class, screen, "listener"));
        client.currentScreen = null;
    }

    private static void scroll(Rng r, CreativeInventoryScreen screen) {
        ScreenHandler h = screen.getScreenHandler();
        float pos = r.chance(0.3) ? 0.0F : r.nextInt(101) / 100.0F;
        call(h.getClass(), h, "scrollItems", pos);
    }

    private static void screenClick(StringBuilder b, Rng r, CreativeInventoryScreen screen, ClientPlayerEntity player, int tab) {
        ScreenHandler h = screen.getScreenHandler();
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
        // HandledScreen.mouseClicked: where the click was (outside the screen for -999)
        Reflect.set(CreativeInventoryScreen.class, screen, "lastClickOutsideBounds", index == -999);
        b.append("\"click\":[").append(index).append(',').append(button).append(',').append(mode).append(']');
        b.append(",\"menu\":");
        if (items && slot != null && index < 45) {
            b.append('"').append(ClickDump.hex(slot.getStack())).append('"');
        } else {
            b.append("null");
        }
        call(HandledScreen.class, screen, "onMouseClick", slot, slot == null ? -999 : slot.id, button, SlotActionType.values()[mode]);
    }

    private static void serverSlot(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        int window = r.chance(0.85) ? 0 : -1;
        int slot = window == -1 ? -1 : r.nextInt(46);
        ItemStack s = r.chance(0.3) ? ItemStack.EMPTY : ClickDump.stack(r, ClickDump.ITEMS);
        b.append("\"server_slot\":[").append(window).append(',').append(slot).append("],\"item\":\"").append(ClickDump.hex(s)).append('"');
        client.getNetworkHandler().onScreenHandlerSlotUpdate(new ScreenHandlerSlotUpdateS2CPacket(window, slot, s));
    }

    private static void pick(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        PlayerInventory inv = player.inventory;
        if (r.chance(0.25)) {
            loadHotbar(b, r, client, player);
            return;
        }
        // a stack the inventory holds (selects or swaps it), a variant of it, or another one
        ItemStack held = inv.main.get(r.nextInt(36));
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
        inv.addPickBlock(pick);
        client.interactionManager.clickCreativeStack(player.getStackInHand(net.minecraft.util.Hand.MAIN_HAND), 36 + inv.selectedSlot);
    }

    /** A saved toolbar loaded with its key (hotbar key + load key, no screen open): the real {@code method_14550}. */
    private static void loadHotbar(StringBuilder b, Rng r, MinecraftClient client, ClientPlayerEntity player) {
        int i = r.nextInt(9);
        java.util.List<ItemStack> saved = storage(client).getSavedHotbar(i);
        b.append("\"load_hotbar\":[");
        for (int k = 0; k < 9; k++) {
            ItemStack s = r.chance(0.5) ? ClickDump.stack(r, ClickDump.ITEMS) : ItemStack.EMPTY;
            saved.set(k, s);
            b.append(k > 0 ? "," : "").append('"').append(ClickDump.hex(s)).append('"');
        }
        b.append(']');
        CreativeInventoryScreen.onHotbarKeyPress(client, i, true, false);
    }

    /** The client's saved toolbars ({@code hotbar.nbt} in a scratch directory: never read or written here). */
    private static HotbarStorage storage(MinecraftClient client) {
        if (client.getCreativeHotbarStorage() == null) {
            try {
                Reflect.set(MinecraftClient.class, client, "creativeHotbarStorage",
                        new HotbarStorage(java.nio.file.Files.createTempDirectory("ghast-hotbar").toFile(), null));
            } catch (java.io.IOException e) {
                throw new UncheckedIOException(e);
            }
        }
        return client.getCreativeHotbarStorage();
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
        client.interactionManager.clickSlot(h.syncId, slot, button, SlotActionType.values()[mode], player);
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

    private static void packets(StringBuilder b, CapturingConnection net) {
        b.append('[');
        for (int k = 0; k < net.sent.size(); k++) {
            Packet<?> p = net.sent.get(k);
            b.append(k > 0 ? "," : "").append('"');
            if (p instanceof CreativeInventoryActionC2SPacket c) {
                b.append('c').append(body(c));
            } else if (p instanceof ClickSlotC2SPacket w) {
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
