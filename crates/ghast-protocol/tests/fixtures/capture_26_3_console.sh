#!/bin/bash
# Console commands of the 26.3 capture (`capture_26_3.bin.zz`, see `tests/capture_26_3.rs`).
#
# Recipe: a vanilla 26.3 server (offline mode, `level-type=minecraft:flat`, view and
# simulation distance 2, difficulty easy, `spawn-monsters=false`, fresh world) on a local
# port with its console on a FIFO. A few seconds after it prints "Done", start
#   cargo run -p ghast-protocol --features v26_3 --example login_26_3 -- \
#     127.0.0.1:<port> GhastCapture 90 capture_26_3.bin.zz
# and, 3 s later, this script with the FIFO path as its only argument. The commands are
# timed relative to that start.
F="$1"; P=GhastCapture
c() { echo "$*" > "$F"; sleep 0.4; }
sleep 4
c "kill @e[type=!player]"
sleep 1
c "kill @e[type=!player]"
c "setworldspawn 0 -60 0"
c "gamerule spawn_mobs false"
c "tp $P 0.5 -60 0.5 0 0"
c "fill -3 -61 -3 22 -61 8 stone"
c "item replace entity $P weapon.mainhand with air"
c "setblock 1 -60 0 oak_sign[rotation=4]"
sleep 8
c "data merge block 1 -60 0 {back_text:{messages:[\"b1\",\"b2\",\"b3\",\"b4\"],color:\"red\",has_glowing_text:true}}"
c "give $P diamond_sword[enchantments={sharpness:5,unbreaking:3},custom_name=\"Ghast Blade\",lore=[\"line one\"],damage=5]"
c "give $P written_book[written_book_content={title:\"Capture\",author:\"ghast\",pages:[\"page one\",\"page two\"]}]"
c "give $P writable_book[writable_book_content={pages:[\"draft\"]}]"
c "give $P decorated_pot[pot_decorations={back:\"minecraft:angler_pottery_sherd\",left:\"minecraft:brick\",front:{id:\"minecraft:blade_pottery_sherd\"}}]"
c "give $P diamond_chestplate[trim={material:\"minecraft:gold\",pattern:\"minecraft:coast\"}]"
c "give $P iron_helmet[trim={material:{palette_id:\"minecraft:gold\",description:\"Shiny\"},pattern:\"minecraft:eye\"}]"
c "give $P goat_horn[instrument=\"minecraft:sing_goat_horn\"]"
c "give $P goat_horn[instrument={sound_event:\"minecraft:item.goat_horn.sound.0\",use_duration:7,range:256,durability_damage:3,description:\"Loud\"}]"
c "give $P firework_rocket[fireworks={flight_duration:2,explosions:[{shape:\"star\",colors:[I;16711680],fade_colors:[I;255],has_trail:true,has_twinkle:true}]}] 3"
c "give $P white_banner[banner_patterns=[{pattern:\"minecraft:stripe_top\",color:\"red\"},{pattern:\"minecraft:creeper\",color:\"black\"}]]"
c "give $P bundle[bundle_contents=[{id:\"minecraft:diamond\",count:3},{id:\"minecraft:stick\",components:{\"minecraft:waxed\":{}}}]]"
c "give $P oak_sign[sign_text_front={messages:[\"f1\",\"f2\",\"f3\",\"f4\"],color:\"red\",has_glowing_text:true},sign_text_back={messages:[\"b1\",\"\",\"\",\"\"],filtered_messages:[\"x\",\"\",\"\",\"\"]}]"
c "give $P potion[potion_contents={potion:\"minecraft:strength\",custom_effects:[{id:\"minecraft:speed\",amplifier:1,duration:200}]}]"
c "give $P tipped_arrow[potion_contents={potion:\"minecraft:poison\"}] 4"
c "give $P stick[cooking_fuel={burn_time:100,speed_multiplier:2.0f},compostable={layers:3},villager_food={nutrition:4}]"
c "give $P stick[cooking_fuel={burn_time:\"minecraft:cooking/time_coal\",speed_multiplier:\"minecraft:cooking/speed_default\"},brewing_fuel={uses:\"minecraft:brewing/uses_default\",speed_multiplier:1.5f}]"
c "give $P stick[brewing_fuel={uses:5,speed_multiplier:\"minecraft:brewing/speed_default\"},compostable={layers:\"minecraft:compostable/low\"}]"
c "give $P stick[mob_visibility={targeting_entity_types:\"minecraft:zombie\",visibility:0.5f},provides_pottery_pattern=\"minecraft:angler\",block_transformer=\"minecraft:axe\"]"
c "give $P stick[mob_visibility={targeting_entity_types:\"#minecraft:skeletons\",visibility:2.0f},waxed={},cushion/color=\"red\"]"
c "give $P stick[attack_animation={type:\"stab\",duration:5},interact_animation={type:\"stab\",duration:9}]"
c "give $P apple[!minecraft:food,!minecraft:consumable]"
c "give $P diamond_spear[!minecraft:attack_animation]"
c "give $P chorus_fruit[consumable={on_consume_effects:[{type:\"minecraft:teleport_randomly\",diameter:8.0f,directional_particles:false}]}]"
c "give $P white_cushion"
c "give $P poplar_boat"
c "give $P orange_poplar_leaves"
c "give $P abandoned_camp_map"
c "give $P straw_bed"
c "give $P red_shrub"
c "give $P shelf_mushroom"
c "give $P poplar_hanging_sign"
c "give $P black_concrete_stairs 8"
c "give $P red_wool_slab"
c "give $P honeycomb"
sleep 1
c "summon cushion 3 -60 3 {color:\"red\"}"
c "summon poplar_boat 4 -60 -2"
c "summon pig 6 -60 6"
c "summon villager 7 -60 5"
c "summon armor_stand 5 -60 4"
c "summon zombie 8 -60 2 {NoAI:1b}"
c "fill 10 -61 0 22 -61 0 redstone_block"
c "fill 10 -60 0 22 -60 0 powered_rail[shape=east_west]"
c "summon minecart 10.5 -60 0.5 {Motion:[0.8d,0.0d,0.0d]}"
c "summon falling_block 2 -54 -2 {BlockState:\"minecraft:sand\",Time:1}"
c "particle minecraft:flame 0 -59 0 0.5 0.5 0.5 0.01 50 force"
c "particle minecraft:dust{color:[1.0,0.0,0.0],scale:1.0} 0 -59 0 0.2 0.2 0.2 0 10"
c "particle minecraft:orange_poplar_leaves 0 -58 0 0.5 0.5 0.5 0 10"
c "particle minecraft:block{block_state:\"minecraft:stone\"} 0 -59 0 0.3 0.3 0.3 0 10"
c "particle minecraft:item{item:\"minecraft:diamond\"} 0 -59 0 0.3 0.3 0.3 0.1 5"
c "setblock 2 -59 2 glowstone"
c "setblock 3 -59 -1 torch"
c "team add ghastteam"
c "team modify ghastteam color red"
c "team modify ghastteam prefix \"[g] \""
c "team join ghastteam $P"
c "bossbar add ghast:b \"Boss\""
c "bossbar set ghast:b players $P"
c "effect give $P minecraft:speed 30 1"
c "xp add $P 100"
c "title $P title \"capture\""
c "advancement grant $P only minecraft:story/root"
c "advancement grant $P only minecraft:story/mine_stone"
c "posteffect add $P minecraft:creeper"
c "posteffect add $P minecraft:invert"
c "posteffect list $P"
c "swing $P"
c "execute as @e[type=zombie] run swing @s offhand stab"
c "swing @e[type=armor_stand] mainhand whack 10"
c "time set 13000"
c "weather rain"
sleep 3
c "effect give $P minecraft:resistance 60 4"
c "summon tnt 14 -60 7 {fuse:10}"
sleep 3
c "gamemode creative $P"
sleep 1
c "gamemode spectator $P"
sleep 1
c "gamemode adventure $P"
sleep 1
c "gamemode survival $P"
sleep 3
c "posteffect remove $P minecraft:creeper"
c "kill $P"
sleep 4
c "tp $P 0.5 -60 0.5"
c "kill @e[type=item]"
c "kill @e[type=experience_orb]"
c "setblock 1 -59 1 sea_lantern"
c "fill -1 -57 -1 3 -57 3 stone"
c "swing @e[type=zombie] mainhand"
c "summon falling_block 1 -50 3 {BlockState:\"minecraft:gravel\",Time:1}"
c "data merge entity @e[type=pig,limit=1] {Motion:[0.5d,0.3d,0.0d]}"
sleep 2
c "tp $P ~ ~ ~ ~90 ~10"
c "tp $P ~1 ~ ~"
echo console-done
