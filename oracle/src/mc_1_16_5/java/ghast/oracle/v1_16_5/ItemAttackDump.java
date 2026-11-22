package ghast.oracle.v1_16_5;

import com.google.common.collect.Multimap;
import ghast.oracle.Json;
import net.minecraft.client.network.ClientPlayerEntity;
import net.minecraft.entity.EquipmentSlot;
import net.minecraft.entity.attribute.AttributeContainer;
import net.minecraft.entity.attribute.EntityAttribute;
import net.minecraft.entity.attribute.EntityAttributeInstance;
import net.minecraft.entity.attribute.EntityAttributeModifier;
import net.minecraft.entity.attribute.EntityAttributes;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.util.registry.Registry;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

/**
 * {@code item_attacks.jsonl.gz}: what each item adds to the attack attributes when held in the main
 * hand.
 *
 * <p>First line {@code {"type":"base","attack_damage","attack_speed"}}: the base values of the real
 * player's {@code generic.attack_damage} / {@code generic.attack_speed} instances. Then per item of
 * {@code Registry.ITEM} (a stack of the item, no tag): every modifier of
 * {@code ItemStack.getAttributeModifiers(MAINHAND)} (attribute id, operation, amount, UUID; sorted
 * by attribute id then UUID: the multimap order is a hash order), and {@code attack_damage} /
 * {@code attack_speed}: the player's attribute values after the modifiers were applied the way a
 * server applies a newly held stack ({@code addTemporaryModifiers}); they are removed again
 * ({@code removeModifiers}) before the next item.
 *
 * <p>Real: the item classes, {@code ItemStack.getAttributeModifiers}, the player's attribute
 * container and its value computation. Faked: nothing beyond the movement harness's player (a
 * client player in a stub world; the attribute container is the same class a server-side player
 * uses).
 */
final class ItemAttackDump {
    private ItemAttackDump() {}

    static void lines(Consumer<String> sink) {
        ClientPlayerEntity player = ClickDump.newRun().player;
        AttributeContainer attrs = player.getAttributes();
        EntityAttributeInstance damage = player.getAttributeInstance(EntityAttributes.GENERIC_ATTACK_DAMAGE);
        EntityAttributeInstance speed = player.getAttributeInstance(EntityAttributes.GENERIC_ATTACK_SPEED);
        sink.accept(new Json().beginObject().field("type", "base")
                .fieldF64("attack_damage", damage.getBaseValue())
                .fieldF64("attack_speed", speed.getBaseValue()).endObject().toString());
        for (Item item : Registry.ITEM) {
            ItemStack stack = new ItemStack(item);
            Multimap<EntityAttribute, EntityAttributeModifier> mods = stack.getAttributeModifiers(EquipmentSlot.MAINHAND);
            List<Map.Entry<EntityAttribute, EntityAttributeModifier>> sorted = new ArrayList<>(mods.entries());
            sorted.sort(Comparator.<Map.Entry<EntityAttribute, EntityAttributeModifier>, String>comparing(
                    e -> Registry.ATTRIBUTE.getId(e.getKey()).toString()).thenComparing(e -> e.getValue().getId().toString()));
            Json j = new Json().beginObject().field("type", "item").field("id", Registry.ITEM.getRawId(item));
            j.field("name", Registry.ITEM.getId(item).toString());
            j.key("modifiers").beginArray();
            for (Map.Entry<EntityAttribute, EntityAttributeModifier> e : sorted) {
                EntityAttributeModifier m = e.getValue();
                j.beginObject().field("attribute", Registry.ATTRIBUTE.getId(e.getKey()).toString())
                        .field("op", m.getOperation().getId())
                        .fieldF64("amount", m.getValue()).field("uuid", m.getId().toString()).endObject();
            }
            j.endArray();
            attrs.addTemporaryModifiers(mods);
            j.fieldF64("attack_damage", damage.getValue());
            j.fieldF64("attack_speed", speed.getValue());
            attrs.removeModifiers(mods);
            if (damage.getValue() != damage.getBaseValue() || speed.getValue() != speed.getBaseValue()) {
                throw new IllegalStateException("modifiers of " + item + " not removed");
            }
            sink.accept(j.endObject().toString());
        }
        Harness.releaseKeys();
    }
}
