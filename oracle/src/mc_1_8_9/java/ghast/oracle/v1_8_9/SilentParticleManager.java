package ghast.oracle.v1_8_9;

import net.minecraft.client.particle.ParticleManager;
import net.minecraft.entity.Entity;
import net.minecraft.client.particle.ParticleType;

/**
 * Particle manager that drops the hit emitters and block-breaking particles. Allocated without its
 * constructor (no textures); attacks and digs ask for particles, which are drawn only and never reach
 * the player's state.
 */
final class SilentParticleManager extends ParticleManager {
    private SilentParticleManager() {
        super(null, null); // never called: instances come from Reflect.allocate
    }

    static SilentParticleManager create() {
        return Reflect.allocate(SilentParticleManager.class);
    }

    @Override
    public void addEmitter(Entity entity, ParticleType type) {
    }

    @Override
    public void addBlockBreakingParticles(net.minecraft.util.math.BlockPos pos, net.minecraft.util.math.Direction direction) {
    }

    @Override
    public void addBlockBreakParticles(net.minecraft.util.math.BlockPos pos, net.minecraft.block.BlockState state) {
    }
}
