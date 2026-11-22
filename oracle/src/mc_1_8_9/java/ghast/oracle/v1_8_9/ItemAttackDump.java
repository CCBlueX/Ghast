package ghast.oracle.v1_8_9;

import com.google.common.collect.Multimap;
import ghast.oracle.Json;
import net.minecraft.entity.attribute.AbstractEntityAttributeContainer;
import net.minecraft.entity.attribute.AttributeModifier;
import net.minecraft.entity.attribute.EntityAttributeInstance;
import net.minecraft.entity.attribute.EntityAttributes;
import net.minecraft.entity.player.ClientPlayerEntity;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

/**
 * {@code item_attacks.jsonl.gz}: what each item adds to the attack attributes when held.
 *
 * <p>First line {@code {"type":"base","attack_damage"}}: the base value of the real player's
 * {@code generic.attackDamage} instance. Then per item of {@code Item.REGISTRY} (a stack of the
 * item, damage 0, no NBT): every modifier of {@code ItemStack.getAttributes()} (attribute name,
 * operation, amount, UUID; sorted by attribute name then UUID: the multimap order is a hash
 * order), and {@code attack_damage}: the player's attribute value after the modifiers were applied
 * the way a server applies a newly held stack ({@code replaceAll}) — they are removed again
 * ({@code removeAll}) before the next item.
 *
 * <p>Real: the item classes, {@code ItemStack.getAttributes}, the player's attribute container and
 * its {@code computeValue}. Faked: nothing beyond the movement harness's player (a client player
 * in a stub world; the attribute container is the same class a server-side player uses).
 */
final class ItemAttackDump {
    private ItemAttackDump() {}

    static void lines(Consumer<String> sink) {
        ClientPlayerEntity player = ClickDump.newRun().player;
        AbstractEntityAttributeContainer attrs = player.getAttributeContainer();
        EntityAttributeInstance damage = attrs.get(EntityAttributes.GENERIC_ATTACK_DAMAGE);
        sink.accept(new Json().beginObject().field("type", "base")
                .fieldF64("attack_damage", damage.getBaseValue()).endObject().toString());
        for (Object o : Item.REGISTRY) {
            Item item = (Item) o;
            ItemStack stack = new ItemStack(item);
            Multimap<String, AttributeModifier> mods = stack.getAttributes();
            List<Map.Entry<String, AttributeModifier>> sorted = new ArrayList<>(mods.entries());
            sorted.sort(Comparator.<Map.Entry<String, AttributeModifier>, String>comparing(Map.Entry::getKey)
                    .thenComparing(e -> e.getValue().getId().toString()));
            Json j = new Json().beginObject().field("type", "item").field("id", Item.getRawId(item));
            j.field("name", Item.REGISTRY.getIdentifier(item).toString());
            j.key("modifiers").beginArray();
            for (Map.Entry<String, AttributeModifier> e : sorted) {
                AttributeModifier m = e.getValue();
                j.beginObject().field("attribute", e.getKey()).field("op", m.getOperation())
                        .fieldF64("amount", m.getAmount()).field("uuid", m.getId().toString()).endObject();
            }
            j.endArray();
            attrs.replaceAll(mods);
            j.fieldF64("attack_damage", damage.getValue());
            attrs.removeAll(mods);
            if (damage.getValue() != damage.getBaseValue()) {
                throw new IllegalStateException("modifiers of " + item + " not removed");
            }
            sink.accept(j.endObject().toString());
        }
        Harness.releaseKeys();
    }
}
