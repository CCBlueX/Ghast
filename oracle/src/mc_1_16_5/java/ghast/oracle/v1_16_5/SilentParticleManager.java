package ghast.oracle.v1_16_5;

import net.minecraft.block.BlockState;
import net.minecraft.client.particle.ParticleManager;
import net.minecraft.entity.Entity;
import net.minecraft.particle.ParticleEffect;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.Direction;

/**
 * Particle manager that drops the hit emitters and block-breaking particles. Allocated without its
 * constructor (no textures); attacks and digs ask for particles, which are drawn only and never reach
 * the player's state.
 */
final class SilentParticleManager extends ParticleManager {
    private static SilentParticleManager instance;

    private SilentParticleManager() {
        super(null, null); // never called: instances come from Reflect.allocate
    }

    static SilentParticleManager get() {
        if (instance == null) {
            instance = Reflect.allocate(SilentParticleManager.class);
        }
        return instance;
    }

    @Override
    public void addEmitter(Entity entity, ParticleEffect parameters) {
    }

    @Override
    public void addEmitter(Entity entity, ParticleEffect parameters, int maxAge) {
    }

    @Override
    public void addBlockBreakingParticles(BlockPos pos, Direction direction) {
    }

    @Override
    public void addBlockBreakParticles(BlockPos pos, BlockState state) {
    }
}
