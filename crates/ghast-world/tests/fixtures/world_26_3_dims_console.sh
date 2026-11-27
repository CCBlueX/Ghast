#!/bin/bash
# Console commands of the 26.3 dimension capture (`world_26_3_dims.bin.zz`, see `tests/v26_3.rs`).
#
# Recipe: a vanilla 26.3 server (offline mode, default world type, `level-seed=263`,
# `generate-structures=false`, view and simulation distance 2, `spawn-monsters=false`,
# `initial-enabled-packs=vanilla,file/ghast_dims`, fresh world) with the data pack
# `world/datapacks/ghast_dims` in place before the first start:
#   pack.mcmeta                              {"pack":{"description":"...","min_format":121,"max_format":[121,0]}}
#   data/minecraft/dimension_type/the_nether.json   the jar's own file, unchanged (an override:
#                                            the server then sends the entry's data)
#   data/ghast/dimension_type/tall.json      the jar's overworld.json with min_y -128, height 512,
#                                            logical_height 512
#   data/ghast/dimension/tall.json           {"type":"ghast:tall","generator":{"type":"minecraft:flat",
#                                            "settings":{"biome":"minecraft:plains","features":false,
#                                            "lakes":false,"structure_overrides":[],"layers":[
#                                            bedrock 1, stone 2, grass_block 1]}}}
# Its console on a FIFO; a few seconds after "Done", start
#   cargo run -p ghast-protocol --example login_26_3 -- 127.0.0.1:<port> GhastDims 70 raw.bin.zz
# and, 3 s later, this script with the FIFO path as its only argument. Then reduce it:
#   GHAST_DIMS_CAPTURE=raw.bin.zz GHAST_DIMS_FIXTURE_OUT=world_26_3_dims.bin.zz \
#   GHAST_PROBE_OUT=probes.tsv cargo test -p ghast-world --test v26_3 -- --ignored reduce_dimension_capture
# and send `execute in <dimension> if block <x y z> <state>` for every probe line to the same
# server (ticks stay frozen, the areas force-loaded): all printed "Test passed".
F="$1"; P=GhastDims
c() { echo "$*" > "$F"; sleep 0.3; }
sleep 4
c "tick freeze"
c "gamerule random_tick_speed 0"
c "gamemode spectator $P"
for d in minecraft:the_nether minecraft:the_end ghast:tall; do
  c "execute in $d run forceload add -24 -24 23 23"
done
sleep 3
# Blocks at the lowest and highest rows, set before the chunks are sent (chunk data) ...
c "execute in minecraft:the_nether run setblock 1 0 1 gold_block"
c "execute in minecraft:the_nether run setblock 1 255 1 gold_block"
c "execute in minecraft:the_end run setblock 1 0 1 gold_block"
c "execute in minecraft:the_end run setblock 1 255 1 gold_block"
c "execute in ghast:tall run setblock 1 -128 1 gold_block"
c "execute in ghast:tall run setblock 1 383 1 gold_block"
c "execute in ghast:tall run fill -3 380 -3 3 382 3 glass"
sleep 1
c "execute in minecraft:the_nether run tp $P 0.5 70 0.5"
sleep 6
# ... and while the player is there (block updates).
c "execute in minecraft:the_nether run setblock 2 0 2 diamond_block"
c "execute in minecraft:the_nether run setblock 2 255 2 diamond_block"
c "execute in minecraft:the_nether run fill 4 64 4 9 66 9 nether_bricks"
sleep 2
c "execute in minecraft:the_end run tp $P 0.5 70 0.5"
sleep 6
c "execute in minecraft:the_end run setblock 2 0 2 diamond_block"
c "execute in minecraft:the_end run setblock 2 255 2 diamond_block"
sleep 2
c "execute in ghast:tall run tp $P 0.5 -124 0.5"
sleep 6
c "execute in ghast:tall run setblock 2 -128 2 diamond_block"
c "execute in ghast:tall run setblock 2 383 2 diamond_block"
c "execute in ghast:tall run fill 4 -124 4 9 -110 9 oak_planks"
sleep 2
c "execute in ghast:tall run tp $P 0.5 381 0.5"
sleep 4
c "execute in minecraft:overworld run tp $P 0.5 100 0.5"
sleep 6
c "list"
